//! Staged waking (docs/staging, card #1599): every region exists from
//! birth, but a region only learns once it is awake, and the next region
//! wakes when the one beneath stops improving.
//!
//! Two regions in the facing world: sight (a one-step predictor with no
//! memory) and memory (the clone learner of docs/hold). Sight is awake at
//! birth. When sight's forecast error stops falling it is labelled, and if
//! it is *stuck* (it beats a base-rate control that ignores the input, but
//! not by much) memory wakes. If its error is *mastered* (low) memory wakes
//! too. If it is *noise-limited* (no better than the control) nothing wakes:
//! pure randomness must not look stuck (D44 ruling 3, D59, Q16).
//!
//! One [`Progress`] measures every region, so curiosity (#444) can reuse it.
//! Off by default: only [`live_staged`] uses it.
//!
//! [`Stages`] is the same rule in the grid (D85): the brain's regions wake
//! in four stages (docs/brain § 1), and a sleeping stage's routes carry
//! nothing (docs/routing). Off by default: only `Apprentice::staged` uses it.

use crate::clones::{Clones, Settings};
use crate::facing::{
    ClonesLearner, FEATURES, Learner, Life, Memory, PROBED_VIEWS, Predictor, Score, Stage, World,
    score_in,
};
use crate::model::{Belief, KINDS, error, one_hot};
use crate::network::NetError;
use crate::rng::Rng;
use crate::routing::{self, Table};
use crate::world::Cell;

/// Regions, in wake order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Sight,
    Memory,
}

/// What a flat region's error says about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    /// Error low and steady.
    Mastered,
    /// Error high and steady, yet better than a control that ignores the
    /// input: the region lacks something it cannot get from the percept.
    Stuck,
    /// Error no better than the control: nothing to learn here.
    NoiseLimited,
}

/// Thresholds, fixed on tuning seeds before judging.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rule {
    /// Steps in each of the two windows compared.
    pub window: usize,
    /// Steps between checks.
    pub check: usize,
    /// Improvement in normalised error below which a check is flat.
    pub eps: f64,
    /// Flat checks in a row before the region counts as flat.
    pub hold: usize,
    /// Normalised error at or below which a flat region is mastered.
    pub low: f64,
    /// A flat region within this of the control (error ≥ 1 − margin) is
    /// noise-limited.
    pub margin: f64,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            window: 1_000,
            check: 500,
            eps: 0.02,
            hold: 2,
            low: 0.188,
            margin: 0.1,
        }
    }
}

impl Rule {
    /// Rejects a rule whose `check` does not divide `window`: integer division
    /// would silently shorten both windows below the requested length.
    pub fn validate(&self) -> Result<(), String> {
        if self.check == 0 || self.window < self.check {
            return Err("--check must be at least 1 and no more than --window".into());
        }
        if !self.window.is_multiple_of(self.check) {
            return Err(format!(
                "--check {} must divide --window {}",
                self.check, self.window
            ));
        }
        Ok(())
    }
}

/// A region's error against the control, over time.
#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    rule: Rule,
    /// Sums of (region error, control error) and steps, per `check` block.
    blocks: Vec<(f64, f64, usize)>,
    open: (f64, f64, usize),
    flat_checks: usize,
}

impl Progress {
    pub fn new(rule: Rule) -> Self {
        Self {
            rule,
            blocks: Vec::new(),
            open: (0.0, 0.0, 0),
            flat_checks: 0,
        }
    }

    /// Takes in one step's `error` and the control's error on the same
    /// data. At each check, returns the label if the region is now flat.
    pub fn record(&mut self, error: f64, base: f64) -> Option<(f64, Option<Label>)> {
        self.open.0 += error;
        self.open.1 += base;
        self.open.2 += 1;
        if self.open.2 < self.rule.check {
            return None;
        }
        self.blocks.push(std::mem::take(&mut self.open));
        let per = (self.rule.window / self.rule.check).max(1);
        if self.blocks.len() < 2 * per {
            return Some((self.normalised(0, per).unwrap_or(1.0), None));
        }
        let now = self.normalised(0, per).unwrap_or(1.0);
        let before = self.normalised(per, 2 * per).unwrap_or(1.0);
        self.flat_checks = if before - now < self.rule.eps {
            self.flat_checks + 1
        } else {
            0
        };
        let flat = self.flat_checks >= self.rule.hold;
        Some((now, flat.then(|| self.label(now))))
    }

    /// Learning progress: how far normalised error fell between the last
    /// two windows, floored at 0; 0 until two windows are in. Read-only.
    pub fn gain(&self) -> f64 {
        let per = (self.rule.window / self.rule.check).max(1);
        if self.blocks.len() < 2 * per {
            return 0.0;
        }
        let now = self.normalised(0, per).unwrap_or(1.0);
        let before = self.normalised(per, 2 * per).unwrap_or(1.0);
        (before - now).max(0.0)
    }

    /// Error over control, across the `from..to` newest blocks.
    fn normalised(&self, from: usize, to: usize) -> Option<f64> {
        let n = self.blocks.len();
        let blocks = &self.blocks[n.saturating_sub(to)..n.saturating_sub(from)];
        let (e, b) = blocks
            .iter()
            .fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
        (b > 0.0).then(|| e / b)
    }

    fn label(&self, e: f64) -> Label {
        match () {
            _ if e >= 1.0 - self.rule.margin => Label::NoiseLimited,
            _ if e <= self.rule.low => Label::Mastered,
            _ => Label::Stuck,
        }
    }
}

/// A region waking; `R` names it (a facing-world [`Region`] or a grid
/// stage's [`Regions`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wake<R = Region> {
    pub region: R,
    pub step: u64,
    /// What woke it: `None` at birth, else the flat label of the region
    /// beneath.
    pub because: Option<Label>,
}

/// A region's error at a check.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading<R = Region> {
    pub region: R,
    pub step: u64,
    /// Error over the last window, divided by the control's.
    pub error: f64,
}

/// A flat label that woke nothing, or that woke the next region.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flat<R = Region> {
    pub region: R,
    pub step: u64,
    pub label: Label,
}

/// The regions of one grid stage.
pub type Regions = &'static [routing::Region];

/// The grid's stages in wake order (docs/brain § 1, D85): senses and
/// actions, drives (with the mushroom, a value learner, D86), memory,
/// language. Body, Mentor, Neuromod and Caregiver
/// are outside them, awake from birth.
pub const STAGES: [Regions; 4] = {
    use routing::Region::*;
    [
        &[Sensory, Motor],
        &[Prefrontal, Mushroom],
        &[Hippocampus],
        &[Language],
    ]
};

/// Which error gates a stage: model surprise (stages 1 and 3) or the
/// valence forecast error (stage 2). The last stage has no gate.
fn gated_by_surprise(stage: usize) -> Option<bool> {
    match stage {
        0 | 2 => Some(true),
        1 => Some(false),
        _ => None,
    }
}

/// Staged waking in the grid (D85). One [`Progress`] on the top awake
/// stage; when it goes flat and is mastered or stuck, the next stage wakes
/// and the progress starts again. Noise-limited wakes nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct Stages {
    rule: Rule,
    progress: Progress,
    /// Stages awake, 1 to 4: what [`Stages::gate`] lets through.
    awake: usize,
    /// Stages woken so far; takes effect at the next [`Stages::advance`],
    /// so a stage that wakes mid-step changes nothing until the next one.
    woken: usize,
    /// The surprise control: per view square, a running mean of the kind seen.
    mean: Vec<Belief>,
    seen: usize,
    /// The valence control: a running mean of energy felt.
    felt: f64,
    felt_seen: usize,
    pub wakes: Vec<Wake<Regions>>,
    pub readings: Vec<Reading<Regions>>,
    pub flats: Vec<Flat<Regions>>,
}

impl Stages {
    /// Senses and actions awake at birth; the rest wait.
    pub fn new(rule: Rule) -> Self {
        Self::awake_from_birth(rule, 1)
    }

    /// Every stage awake at birth: the control for what staging costs.
    pub fn always(rule: Rule) -> Self {
        Self::awake_from_birth(rule, STAGES.len())
    }

    fn awake_from_birth(rule: Rule, awake: usize) -> Self {
        let wakes = STAGES[..awake]
            .iter()
            .map(|&region| Wake {
                region,
                step: 0,
                because: None,
            })
            .collect();
        Self {
            rule,
            progress: Progress::new(rule),
            awake,
            woken: awake,
            mean: Vec::new(),
            seen: 0,
            felt: 0.0,
            felt_seen: 0,
            wakes,
            readings: Vec::new(),
            flats: Vec::new(),
        }
    }

    /// Stages awake, 1 to 4.
    pub fn awake(&self) -> usize {
        self.awake
    }

    /// Wakes the stages woken since the last call: call at the start of a
    /// step.
    pub fn advance(&mut self) {
        self.awake = self.woken;
    }

    /// `table` with every region of a sleeping stage asleep.
    pub fn gate(&self, table: Table) -> Table {
        STAGES[self.awake..]
            .iter()
            .flat_map(|s| s.iter())
            .fold(table, |t, &r| t.asleep(r))
    }

    /// At `step`, the model's `surprise` at `view`: gates stages 1 and 3.
    pub fn saw(&mut self, step: u64, surprise: f64, view: &[Cell]) {
        if self.mean.len() != view.len() {
            self.mean = vec![[0.0; KINDS]; view.len()];
        }
        let squares = view.len().max(1) as f64;
        let base = view
            .iter()
            .zip(&self.mean)
            .map(|(&c, m)| error(m, c))
            .sum::<f64>()
            / squares;
        self.seen += 1;
        let k = 1.0 / self.seen as f64;
        for (&c, m) in view.iter().zip(&mut self.mean) {
            let hot = one_hot(c);
            for (m, h) in m.iter_mut().zip(hot) {
                *m += k * (h - *m);
            }
        }
        if gated_by_surprise(self.woken - 1) == Some(true) {
            self.check(step, surprise, base);
        }
    }

    /// At `step`, `felt` energy against a forecast off by `reward`: gates
    /// stage 2.
    pub fn felt(&mut self, step: u64, reward: f64, felt: f64) {
        let base = (felt - self.felt).powi(2);
        self.felt_seen += 1;
        self.felt += (felt - self.felt) / self.felt_seen as f64;
        if gated_by_surprise(self.woken - 1) == Some(false) {
            self.check(step, reward * reward, base);
        }
    }

    fn check(&mut self, step: u64, error: f64, base: f64) {
        let region = STAGES[self.woken - 1];
        let Some((e, flat)) = self.progress.record(error, base) else {
            return;
        };
        self.readings.push(Reading {
            region,
            step,
            error: e,
        });
        let Some(label) = flat else {
            return;
        };
        self.flats.push(Flat {
            region,
            step,
            label,
        });
        if label == Label::NoiseLimited || self.woken == STAGES.len() {
            return;
        }
        self.woken += 1;
        self.progress = Progress::new(self.rule);
        self.wakes.push(Wake {
            region: STAGES[self.woken - 1],
            step,
            because: Some(label),
        });
    }
}

/// How the lives differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Memory wakes when sight goes flat.
    Staged,
    /// Memory awake from birth: the control for what staging costs.
    Always,
    /// Percepts replaced by fresh randomness: nothing can be learned.
    Noise,
}

/// Squared error of `guess` against `truth`, per number.
fn mse(guess: &[f64], truth: &[f64]) -> f64 {
    let n = truth.len().max(1) as f64;
    guess
        .iter()
        .zip(truth)
        .map(|(g, t)| (g - t).powi(2))
        .sum::<f64>()
        / n
}

/// The regions, behind one predictor.
pub struct Staged {
    sight: Learner,
    memory: ClonesLearner,
    mode: Mode,
    awake: usize,
    progress: [Progress; 2],
    /// The control: a running mean of the percept, blind to the input.
    mean: Vec<f64>,
    seen: usize,
    t: u64,
    noise: Rng,
    /// The current random percept in [`Mode::Noise`].
    fake: Vec<f64>,
    pub wakes: Vec<Wake>,
    pub readings: Vec<Reading>,
    pub flats: Vec<Flat>,
}

impl Staged {
    fn new(sight: Learner, memory: ClonesLearner, mode: Mode, rule: Rule, seed: u64) -> Self {
        let always = mode == Mode::Always;
        let mut wakes = vec![Wake {
            region: Region::Sight,
            step: 0,
            because: None,
        }];
        if always {
            wakes.push(Wake {
                region: Region::Memory,
                step: 0,
                because: None,
            });
        }
        Self {
            sight,
            memory,
            mode,
            awake: if always { 2 } else { 1 },
            progress: [Progress::new(rule), Progress::new(rule)],
            mean: vec![0.0; FEATURES],
            seen: 0,
            t: 0,
            noise: Rng::new(seed ^ 0xa015e),
            fake: Vec::new(),
            wakes,
            readings: Vec::new(),
            flats: Vec::new(),
        }
    }

    fn fresh(&mut self, len: usize) -> Vec<f64> {
        (0..len).map(|_| 2.0 * self.noise.unit() - 1.0).collect()
    }

    /// Whether `region` is awake.
    pub fn is_awake(&self, region: Region) -> bool {
        match region {
            Region::Sight => true,
            Region::Memory => self.awake > 1,
        }
    }

    fn input(&mut self, percept: &[f64]) -> Vec<f64> {
        if self.mode != Mode::Noise {
            return percept.to_vec();
        }
        if self.fake.is_empty() {
            self.fake = self.fresh(percept.len());
        }
        self.fake.clone()
    }

    fn check(&mut self, region: Region, i: usize, error: f64, base: f64) {
        let Some((e, flat)) = self.progress[i].record(error, base) else {
            return;
        };
        self.readings.push(Reading {
            region,
            step: self.t,
            error: e,
        });
        let Some(label) = flat else {
            return;
        };
        self.flats.push(Flat {
            region,
            step: self.t,
            label,
        });
        let wakes_next = region == Region::Sight
            && self.awake == 1
            && matches!(label, Label::Mastered | Label::Stuck);
        if wakes_next {
            self.awake = 2;
            self.wakes.push(Wake {
                region: Region::Memory,
                step: self.t,
                because: Some(label),
            });
        }
    }
}

impl Predictor for Staged {
    fn width(&self) -> usize {
        self.memory.width()
    }

    fn foresee(&self, percept: &[f64], motor: usize, after: usize) -> [Vec<f64>; 3] {
        let percept = if self.mode == Mode::Noise && !self.fake.is_empty() {
            &self.fake[..]
        } else {
            percept
        };
        if self.awake > 1 {
            return self.memory.foresee(percept, motor, after);
        }
        let [_, one, two] = self.sight.foresee(percept, motor, after);
        [vec![0.0; self.memory.width()], one, two]
    }

    fn learn(&mut self, percept: &[f64], motor: usize, next: &[f64]) {
        let percept = self.input(percept);
        let next = if self.mode == Mode::Noise {
            self.fresh(percept.len())
        } else {
            next.to_vec()
        };
        self.t += 1;
        let base = if self.seen == 0 {
            mse(&vec![0.0; next.len()], &next)
        } else {
            mse(&self.mean, &next)
        };
        let sight = mse(&self.sight.foresee(&percept, motor, 0)[1], &next);
        self.check(Region::Sight, 0, sight, base);
        if self.awake > 1 {
            let memory = mse(&self.memory.foresee(&percept, motor, 0)[1], &next);
            self.check(Region::Memory, 1, memory, base);
        }
        self.seen += 1;
        let k = 1.0 / self.seen as f64;
        for (m, n) in self.mean.iter_mut().zip(&next) {
            *m += k * (n - *m);
        }
        self.sight.learn(&percept, motor, &next);
        if self.awake > 1 {
            Predictor::learn(&mut self.memory, &percept, motor, &next);
        }
        if self.mode == Mode::Noise {
            self.fake = next;
        }
    }
}

/// One staged life's settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StagedLife {
    pub stage: Stage,
    pub mode: Mode,
    pub rule: Rule,
    pub steps: usize,
    pub window: usize,
    /// Learning rate of sight.
    pub rate: f64,
    /// Settings of the clone learner (docs/hold's judged ones).
    pub clones: usize,
    pub recruit: f64,
    pub persist: f64,
    pub jitter: f64,
}

impl StagedLife {
    /// docs/hold's settings, on `stage`.
    pub fn new(stage: Stage, mode: Mode, steps: usize) -> Self {
        Self {
            stage,
            mode,
            rule: Rule::default(),
            steps,
            window: 100,
            rate: 0.05,
            clones: 16,
            recruit: 5.0,
            persist: 1.0,
            jitter: 0.001,
        }
    }
}

/// What a staged life showed.
pub struct Run {
    pub score: Score,
    pub wakes: Vec<Wake>,
    pub readings: Vec<Reading>,
    pub flats: Vec<Flat>,
}

impl Run {
    /// Step at which `region` woke, if it did.
    pub fn woke(&self, region: Region) -> Option<&Wake> {
        self.wakes.iter().find(|w| w.region == region)
    }
}

/// Lives `life` on `seed` and reports its score, wakes and readings.
pub fn live_staged(life: &StagedLife, seed: u64) -> Result<Run, NetError> {
    let world = World::new(life.stage, seed);
    let sight = Learner::new(
        Memory::None,
        FEATURES,
        world.motors(),
        life.rate,
        seed ^ 0x5eed,
    )?;
    let settings = Settings {
        look: FEATURES,
        ring: 0,
        motors: world.motors(),
        clones: life.clones,
        recruit: life.recruit,
        persist: life.persist,
        jitter: life.jitter,
    };
    let memory = ClonesLearner::new(
        Clones::new(settings, seed ^ 0x5eed),
        PROBED_VIEWS * life.clones,
    );
    let mut staged = Staged::new(sight, memory, life.mode, life.rule, seed);
    let as_life = Life {
        stage: life.stage,
        memory: Memory::None,
        ring: false,
        steps: life.steps,
        rate: 0.0,
        window: life.window,
    };
    let score = score_in(world, &mut staged, &as_life, seed);
    Ok(Run {
        score,
        wakes: staged.wakes,
        readings: staged.readings,
        flats: staged.flats,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress_with(errors: impl Iterator<Item = f64>, base: f64) -> Vec<(f64, Option<Label>)> {
        let mut p = Progress::new(Rule {
            window: 20,
            check: 10,
            hold: 2,
            ..Rule::default()
        });
        errors.filter_map(|e| p.record(e, base)).collect()
    }

    fn rule(window: usize, check: usize) -> Rule {
        Rule {
            window,
            check,
            ..Rule::default()
        }
    }

    #[test]
    fn the_default_rule_is_valid() {
        assert_eq!(Rule::default().validate(), Ok(()));
    }

    #[test]
    fn a_check_that_does_not_divide_the_window_is_rejected() {
        // 1000 / 600 would truncate to 1 block and compare 600-step windows.
        assert!(rule(1_000, 600).validate().is_err());
        assert_eq!(rule(1_000, 500).validate(), Ok(()));
    }

    #[test]
    fn a_zero_or_oversized_check_is_rejected() {
        assert!(rule(1_000, 0).validate().is_err());
        assert!(rule(500, 1_000).validate().is_err());
    }

    #[test]
    fn an_improving_region_is_not_flat() {
        let falling = (0..200).map(|t| 1.0 - t as f64 / 250.0);
        let out = progress_with(falling, 1.0);
        assert!(out.iter().all(|(_, flat)| flat.is_none()), "{out:?}");
    }

    #[test]
    fn high_steady_error_below_the_control_is_stuck() {
        let out = progress_with(std::iter::repeat_n(0.5, 200), 1.0);
        assert_eq!(out.last().and_then(|x| x.1), Some(Label::Stuck));
    }

    #[test]
    fn low_steady_error_is_mastered() {
        let out = progress_with(std::iter::repeat_n(0.1, 200), 1.0);
        assert_eq!(out.last().and_then(|x| x.1), Some(Label::Mastered));
    }

    #[test]
    fn error_at_the_control_is_noise_limited_not_stuck() {
        let out = progress_with(std::iter::repeat_n(0.97, 200), 1.0);
        assert_eq!(out.last().and_then(|x| x.1), Some(Label::NoiseLimited));
    }

    #[test]
    fn no_label_before_two_windows() {
        let out = progress_with(std::iter::repeat_n(0.5, 30), 1.0);
        assert!(out.iter().all(|(_, flat)| flat.is_none()));
    }

    #[test]
    fn a_flat_spell_needs_hold_checks_in_a_row() {
        // Flat for one check, then improving again: never reaches hold = 2.
        let errors = std::iter::repeat_n(0.8, 40)
            .chain((0..60).map(|t| 0.8 - t as f64 * 0.005))
            .chain(std::iter::repeat_n(0.5, 10));
        let out = progress_with(errors, 1.0);
        let first = out.iter().position(|x| x.1.is_some());
        assert!(first.is_some_and(|i| i >= 3), "{first:?}");
    }

    fn staged(mode: Mode) -> (Staged, World) {
        let world = World::new(Stage::Matching, 7);
        let sight = Learner::new(Memory::None, FEATURES, world.motors(), 0.05, 1).unwrap();
        let settings = Settings {
            look: FEATURES,
            ring: 0,
            motors: world.motors(),
            clones: 4,
            recruit: 5.0,
            persist: 1.0,
            jitter: 0.001,
        };
        let memory = ClonesLearner::new(Clones::new(settings, 1), 8);
        (Staged::new(sight, memory, mode, Rule::default(), 7), world)
    }

    #[test]
    fn a_sleeping_region_is_untouched_and_unconsulted() {
        let (mut s, _) = staged(Mode::Staged);
        let before = s.memory.clone();
        for t in 0..300 {
            let x: Vec<f64> = (0..FEATURES).map(|i| ((t + i) % 3) as f64).collect();
            let [h, _, _] = s.foresee(&x, 0, 0);
            assert!(h.iter().all(|&v| v == 0.0), "memory must not be consulted");
            Predictor::learn(&mut s, &x, 0, &x);
        }
        assert_eq!(s.memory, before);
        assert!(!s.is_awake(Region::Memory));
    }

    #[test]
    fn always_wakes_memory_at_birth_and_logs_it() {
        let (s, _) = staged(Mode::Always);
        assert!(s.is_awake(Region::Memory));
        assert_eq!(
            s.wakes
                .iter()
                .map(|w| (w.region, w.step))
                .collect::<Vec<_>>(),
            [(Region::Sight, 0), (Region::Memory, 0)]
        );
    }

    #[test]
    fn pure_noise_wakes_nothing_and_reads_noise_limited() {
        let (mut s, _) = staged(Mode::Noise);
        let x = vec![0.0; FEATURES];
        for _ in 0..6_000 {
            let _ = s.foresee(&x, 0, 0);
            Predictor::learn(&mut s, &x, 0, &x);
        }
        assert_eq!(s.wakes.len(), 1, "{:?}", s.wakes);
        assert!(
            s.flats.iter().all(|f| f.label == Label::NoiseLimited) && !s.flats.is_empty(),
            "{:?}",
            s.flats
        );
    }

    #[test]
    fn the_stage_only_moves_forward() {
        let (mut s, _) = staged(Mode::Staged);
        let mut last = s.awake;
        for t in 0..8_000usize {
            let x: Vec<f64> = (0..FEATURES).map(|i| ((t / 7 + i) % 2) as f64).collect();
            Predictor::learn(&mut s, &x, 0, &x);
            assert!(s.awake >= last);
            last = s.awake;
        }
        assert!(s.wakes.windows(2).all(|w| w[0].step <= w[1].step));
    }

    /// Grid stages (D85).
    fn grid_rule() -> Rule {
        Rule {
            window: 20,
            check: 10,
            hold: 2,
            ..Rule::default()
        }
    }

    /// A view that alternates, so the control has something to miss.
    fn view(t: u64) -> [Cell; 9] {
        [if t.is_multiple_of(2) {
            Cell::Empty
        } else {
            Cell::Food
        }; 9]
    }

    #[test]
    fn new_stages_sleep_all_but_the_first() {
        use routing::Region::*;
        let t = Stages::new(grid_rule()).gate(Table::today());
        for r in [Body, Mentor, Sensory, Motor, Neuromod, Caregiver] {
            assert!(t.is_awake(r), "{r:?}");
        }
        for r in [Prefrontal, Hippocampus, Language] {
            assert!(!t.is_awake(r), "{r:?}");
        }
        let always = Stages::always(grid_rule());
        assert_eq!(always.gate(Table::today()), Table::today());
        assert_eq!(always.wakes.len(), STAGES.len());
    }

    #[test]
    fn stages_wake_in_order_and_only_forward() {
        let mut s = Stages::new(grid_rule());
        let mut last = s.awake();
        for t in 1..=600 {
            s.advance();
            let gate = s.gate(Table::today());
            // Perfect forecasts: every gated stage is mastered in turn.
            s.saw(t, 0.0, &view(t));
            s.felt(t, 0.0, if t.is_multiple_of(2) { -1.0 } else { 5.0 });
            // A stage woken mid-step waits for the next advance.
            assert_eq!(s.gate(Table::today()), gate);
            assert!(s.awake() >= last);
            last = s.awake();
        }
        assert_eq!(s.awake(), STAGES.len());
        let woke: Vec<_> = s.wakes.iter().map(|w| w.region).collect();
        assert_eq!(woke, STAGES.to_vec());
        assert!(
            s.wakes[1..]
                .iter()
                .all(|w| w.because == Some(Label::Mastered))
        );
        assert!(s.wakes.windows(2).all(|w| w[0].step < w[1].step));
        assert!(s.readings.windows(2).all(|r| r[0].step <= r[1].step));
        assert!(s.flats.windows(2).all(|f| f[0].step <= f[1].step));
    }

    #[test]
    fn pure_noise_wakes_nothing() {
        let mut s = Stages::new(grid_rule());
        for t in 1..=600 {
            // No better than the control: noise-limited, never stuck.
            s.saw(t, 10.0, &view(t));
        }
        assert_eq!(s.awake(), 1);
        assert_eq!(s.wakes.len(), 1);
        assert!(!s.flats.is_empty());
        assert!(s.flats.iter().all(|f| f.label == Label::NoiseLimited));
    }
}
