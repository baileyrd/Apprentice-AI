//! The transfer harness (docs/transfer, card #1219, D114–D118): raise an
//! apprentice through K worlds that share rules but not layouts, then drop
//! it into an unseen world, with one learned store wiped first, or none, or
//! all of them; a newborn lives the same unseen world. Every number is per
//! seed per arm, so later cards can pair a candidate against it with
//! [`crate::judge`].
//!
//! Not the older bin `transfer` (PR #9), which is a different test.

use std::collections::HashSet;
use std::fmt;
use std::thread;

use crate::episode::{Step, Watch, run_agent};
use crate::life::{self, Learner, Setting, Stay};
use crate::model::{Rates, WorldModel, error};
use crate::sim::{Config, Event, Sim, SimError};
use crate::world::Pos;

/// Window over which sleeps are counted per 1,000 steps.
pub const WINDOW: usize = 1_000;
/// Distance between the starts of successive settle windows.
pub const STRIDE: usize = 100;
/// Steps at the end of the unseen world that set its final sleep level.
pub const TAIL: usize = 2_000;
/// The settle band: final level ± max(`BAND_FLOOR`, `BAND_SHARE` · level).
pub const BAND_FLOOR: f64 = 2.0;
pub const BAND_SHARE: f64 = 0.25;

/// The lives one run compares: K upbringing worlds of one kind, then one
/// unseen world (D114). Built with [`Plan::new`], so its lengths fit the
/// measures.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    upbringing: Config,
    worlds: u64,
    world_steps: usize,
    unseen: Config,
    unseen_steps: usize,
    unseen_offset: u64,
}

/// Why a plan does not fit the measures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// The unseen world is shorter than [`TAIL`] (or [`WINDOW`]).
    UnseenTooShort(usize),
    /// The unseen world's settle windows do not end on its last step.
    UnseenOffStride(usize),
    /// The unseen world's seeds could meet an upbringing world's.
    OffsetOverlaps(u64),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnseenTooShort(n) => write!(f, "unseen world of {n} steps is under {TAIL}"),
            Self::UnseenOffStride(n) => {
                write!(
                    f,
                    "unseen world of {n} steps: {n} − {WINDOW} is not a multiple of {STRIDE}"
                )
            }
            Self::OffsetOverlaps(o) => {
                write!(f, "unseen seed offset {o} is within the upbringing's")
            }
        }
    }
}

impl std::error::Error for PlanError {}

impl Plan {
    /// A plan: `worlds` upbringing worlds of `upbringing`, `world_steps`
    /// each, world i on seed + 100·i; then `unseen` for `unseen_steps` on
    /// seed + `unseen_offset`.
    pub fn new(
        upbringing: Config,
        worlds: u64,
        world_steps: usize,
        unseen: Config,
        unseen_steps: usize,
        unseen_offset: u64,
    ) -> Result<Self, PlanError> {
        if unseen_steps < TAIL.max(WINDOW) {
            return Err(PlanError::UnseenTooShort(unseen_steps));
        }
        if !(unseen_steps - WINDOW).is_multiple_of(STRIDE) {
            return Err(PlanError::UnseenOffStride(unseen_steps));
        }
        if unseen_offset < 100 * worlds {
            return Err(PlanError::OffsetOverlaps(unseen_offset));
        }
        Ok(Self {
            upbringing,
            worlds,
            world_steps,
            unseen,
            unseen_steps,
            unseen_offset,
        })
    }

    /// The baseline (D114): four bush worlds of 1,000 steps, then a new
    /// bush world on seed + 6,000 for 6,000 steps.
    pub fn baseline() -> Self {
        Self {
            upbringing: life::bushes(),
            worlds: life::UPBRINGING,
            world_steps: life::WORLD_STEPS,
            unseen: life::bushes(),
            unseen_steps: 6_000,
            unseen_offset: life::test_offset(&life::bushes()),
        }
    }

    pub fn unseen_steps(&self) -> usize {
        self.unseen_steps
    }
}

/// What is done to the mind at the start of the unseen world (D115).
/// W (words) and C (concepts) are reserved for when those stores exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    /// Experienced: nothing wiped.
    Experienced,
    /// The patterns network.
    Patterns,
    /// The catalog of maps.
    Maps,
    /// Its own values (valence, volatility, last seen, words, neuromod).
    Values,
    /// The mushroom region.
    Mushroom,
    /// All of P, M, V and U: the control.
    Full,
    /// A newborn, never raised.
    Newborn,
}

/// The arms in report order.
pub const ARMS: [Arm; 7] = [
    Arm::Experienced,
    Arm::Patterns,
    Arm::Maps,
    Arm::Values,
    Arm::Mushroom,
    Arm::Full,
    Arm::Newborn,
];

impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Experienced => "E",
            Self::Patterns => "P",
            Self::Maps => "M",
            Self::Values => "V",
            Self::Mushroom => "U",
            Self::Full => "F",
            Self::Newborn => "N",
        }
    }

    fn wipes(self, store: Arm) -> bool {
        self == store || self == Self::Full
    }
}

/// Wipes the stores `arm` names. Experienced and newborn wipe nothing.
pub fn wipe(mind: &mut Learner, arm: Arm) {
    if arm.wipes(Arm::Patterns) {
        mind.model_mut().forget_patterns();
    }
    if arm.wipes(Arm::Maps) {
        mind.model_mut().forget_maps(Rates::default());
    }
    if arm.wipes(Arm::Values) {
        mind.forget_own_values();
    }
    if arm.wipes(Arm::Mushroom) {
        mind.forget_mushroom();
    }
}

/// What the unseen world showed (D116).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unseen {
    /// Meals in the first [`WINDOW`] steps: the main number.
    pub meals_first_1k: u32,
    /// First window start from which sleeps per 1,000 stay in the band.
    pub settle_step: usize,
    pub settled: bool,
    /// Mean prediction error on each square's first sight.
    pub surprise_first_sight: f64,
    pub first_sights: u32,
    pub sleeps_first_1k: u32,
    /// Sleeps per 1,000 steps over the last [`TAIL`] steps.
    pub sleeps_final_per_1k: f64,
    pub sleeps: u32,
    pub meals: u32,
}

/// When sleeps per 1,000 steps settle, from the step of each sleep (0-based,
/// ascending) in a world of `steps` steps: the settle step and whether it
/// settled at all (if not, the step is `steps`). `steps` fits a [`Plan`].
pub fn settle(sleeps_at: &[usize], steps: usize) -> (usize, bool) {
    let count = |from: usize, to: usize| sleeps_at.iter().filter(|&&t| t >= from && t < to).count();
    let level = count(steps - TAIL, steps) as f64 * WINDOW as f64 / TAIL as f64;
    let band = BAND_FLOOR.max(BAND_SHARE * level);
    let inside = |s: usize| (count(s, s + WINDOW) as f64 - level).abs() <= band;
    let starts: Vec<usize> = (0..=steps - WINDOW).step_by(STRIDE).collect();
    let first_in = starts
        .iter()
        .rev()
        .take_while(|&&s| inside(s))
        .last()
        .copied();
    first_in.map_or((steps, false), |s| (s, true))
}

/// Watches the unseen world: first sights before each view is sensed, and
/// when it slept and ate; `extra` is shown every step too.
struct Watcher<'a, W> {
    t: usize,
    seen: HashSet<Pos>,
    surprise: f64,
    sleeps_at: Vec<usize>,
    meals_at: Vec<usize>,
    extra: &'a mut W,
}

impl<W: Watch<Learner>> Watch<Learner> for Watcher<'_, W> {
    fn before(&mut self, mind: &Learner, sim: &Sim) {
        self.extra.before(mind, sim);
        let (at, start) = (sim.pos(), sim.start());
        for dy in -1..=1 {
            for dx in -1..=1 {
                let p = at.shift(dx, dy);
                if self.seen.insert(p) {
                    let belief = mind.model().predict(p.shift(-start.x, -start.y));
                    self.surprise += error(&belief, sim.grid().get(p));
                }
            }
        }
    }

    fn after(&mut self, mind: &Learner, sim: &Sim, step: &Step) {
        self.extra.after(mind, sim, step);
        if step.outcome.slept {
            self.sleeps_at.push(self.t);
        }
        if step.outcome.event == Event::Ate {
            self.meals_at.push(self.t);
        }
        self.t += 1;
    }
}

/// Lives the unseen world of `plan` on `seed` with `mind`.
pub fn unseen(plan: &Plan, mind: &mut Learner, seed: u64) -> Result<Unseen, SimError> {
    unseen_watched(plan, mind, seed, &mut ())
}

/// [`unseen`], with `extra` shown each step as well.
pub fn unseen_watched<W: Watch<Learner>>(
    plan: &Plan,
    mind: &mut Learner,
    seed: u64,
    extra: &mut W,
) -> Result<Unseen, SimError> {
    let steps = plan.unseen_steps;
    let mut sim = Sim::new(plan.unseen.clone(), seed + plan.unseen_offset)?;
    let mut w = Watcher {
        t: 0,
        seen: HashSet::new(),
        surprise: 0.0,
        sleeps_at: Vec::new(),
        meals_at: Vec::new(),
        extra,
    };
    run_agent(&mut sim, mind, &mut [], steps, &mut w);
    let early = |at: &[usize]| at.iter().filter(|&&t| t < WINDOW).count() as u32;
    let tail = w.sleeps_at.iter().filter(|&&t| t >= steps - TAIL).count();
    let (settle_step, settled) = settle(&w.sleeps_at, steps);
    let sights = w.seen.len() as u32;
    Ok(Unseen {
        meals_first_1k: early(&w.meals_at),
        settle_step,
        settled,
        surprise_first_sight: w.surprise / f64::from(sights.max(1)),
        first_sights: sights,
        sleeps_first_1k: early(&w.sleeps_at),
        sleeps_final_per_1k: tail as f64 * WINDOW as f64 / TAIL as f64,
        sleeps: w.sleeps_at.len() as u32,
        meals: w.meals_at.len() as u32,
    })
}

/// A mind raised under `setting` through the upbringing of `plan` on
/// `seed`, with each upbringing world's stay.
pub fn raise(plan: &Plan, setting: Setting, seed: u64) -> Result<(Learner, Vec<Stay>), SimError> {
    let mut mind = setting.mind(seed);
    let stays = (0..plan.worlds)
        .map(|i| {
            life::live(
                &mut mind,
                plan.upbringing.clone(),
                seed + 100 * i,
                plan.world_steps,
            )
        })
        .collect::<Result<_, _>>()?;
    Ok((mind, stays))
}

/// One seed under every arm.
#[derive(Debug, Clone)]
pub struct Row {
    pub seed: u64,
    /// The upbringing worlds (the same for every raised arm).
    pub raised: Vec<Stay>,
    /// The unseen world, in [`ARMS`] order.
    pub arms: Vec<Unseen>,
}

/// Lives `seed` under every arm. Raised arms each re-raise: the apprentice
/// cannot be copied, and raising is deterministic.
pub fn row(plan: &Plan, setting: Setting, seed: u64) -> Result<Row, SimError> {
    row_watched(plan, setting, seed, || ()).map(|(row, _)| row)
}

/// [`row`], with a fresh watcher from `watcher` shown each arm's unseen
/// world; the watchers come back in [`ARMS`] order.
pub fn row_watched<W: Watch<Learner>>(
    plan: &Plan,
    setting: Setting,
    seed: u64,
    watcher: impl Fn() -> W,
) -> Result<(Row, Vec<W>), SimError> {
    let mut raised = Vec::new();
    let mut arms = Vec::with_capacity(ARMS.len());
    let mut watched = Vec::with_capacity(ARMS.len());
    for arm in ARMS {
        let mut mind = if arm == Arm::Newborn {
            setting.mind(seed)
        } else {
            let (mind, stays) = raise(plan, setting, seed)?;
            raised = stays;
            mind
        };
        wipe(&mut mind, arm);
        let mut w = watcher();
        arms.push(unseen_watched(plan, &mut mind, seed, &mut w)?);
        watched.push(w);
    }
    Ok((Row { seed, raised, arms }, watched))
}

/// Why [`rows`] failed.
#[derive(Debug)]
pub enum RowsError {
    Sim(u64, SimError),
    Panicked,
}

impl fmt::Display for RowsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sim(seed, e) => write!(f, "seed {seed}: {e}"),
            Self::Panicked => write!(f, "a worker panicked"),
        }
    }
}

impl std::error::Error for RowsError {}

/// [`row`] for every seed, spread over the machine's cores, in seed order.
pub fn rows(plan: &Plan, setting: Setting, seeds: &[u64]) -> Result<Vec<Row>, RowsError> {
    let workers = thread::available_parallelism().map_or(1, |n| n.get());
    let chunk = seeds.len().div_ceil(workers).max(1);
    let one = |seed: u64| row(plan, setting, seed).map_err(|e| RowsError::Sim(seed, e));
    let parts: Vec<Result<Vec<Row>, RowsError>> = thread::scope(|scope| {
        let handles: Vec<_> = seeds
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(|&s| one(s)).collect()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or(Err(RowsError::Panicked)))
            .collect()
    });
    let mut all = Vec::with_capacity(seeds.len());
    for part in parts {
        all.extend(part?);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::Recall;

    const STEPS: usize = 6_000;

    #[test]
    fn no_sleeps_settles_at_once() {
        assert_eq!(settle(&[], STEPS), (0, true));
    }

    #[test]
    fn early_burst_settles_after_it() {
        // Ten sleeps in the first 500 steps, then one per 1,000 steps.
        let mut at: Vec<usize> = (0..10).map(|i| i * 50).collect();
        at.extend((1..6).map(|k| k * 1_000 + 500));
        // Level 1 (two sleeps in the tail), band ±2: the window from 300
        // holds 4 burst sleeps, the one from 400 holds 2.
        assert_eq!(settle(&at, STEPS), (400, true));
    }

    #[test]
    fn late_burst_never_settles() {
        // Quiet until a burst in steps 5,000–5,999 that the tail averages.
        let at: Vec<usize> = (0..20).map(|i| 5_000 + i * 50).collect();
        // Level 10, band ±2.5: the last window holds 20.
        assert_eq!(settle(&at, STEPS), (STEPS, false));
    }

    #[test]
    fn plans_must_fit_the_measures() {
        let b = life::bushes;
        assert_eq!(
            Plan::new(b(), 4, 1_000, b(), 1_500, 6_000),
            Err(PlanError::UnseenTooShort(1_500))
        );
        assert_eq!(
            Plan::new(b(), 4, 1_000, b(), 6_050, 6_000),
            Err(PlanError::UnseenOffStride(6_050))
        );
        assert_eq!(
            Plan::new(b(), 4, 1_000, b(), 6_000, 300),
            Err(PlanError::OffsetOverlaps(300))
        );
        assert_eq!(
            Plan::new(b(), 4, 1_000, b(), 6_000, 6_000),
            Ok(Plan::baseline())
        );
    }

    #[test]
    fn full_wipe_equals_each_wipe_in_turn() {
        let plan = Plan::new(life::bushes(), 1, 300, life::bushes(), 2_000, 6_000).unwrap();
        let setting = Setting::from(Recall::default());
        let lived = |wipes: &[Arm]| {
            let (mut mind, _) = raise(&plan, setting, 101).unwrap();
            for &arm in wipes {
                wipe(&mut mind, arm);
            }
            unseen(&plan, &mut mind, 101).unwrap()
        };
        let parts = [Arm::Patterns, Arm::Maps, Arm::Values, Arm::Mushroom];
        assert_eq!(lived(&[Arm::Full]), lived(&parts));
    }

    #[test]
    fn experienced_and_newborn_wipe_nothing() {
        let plan = Plan::new(life::bushes(), 1, 300, life::bushes(), 2_000, 6_000).unwrap();
        let setting = Setting::from(Recall::default());
        let lived = |arm: Arm| {
            let mut mind = setting.mind(101);
            wipe(&mut mind, arm);
            unseen(&plan, &mut mind, 101).unwrap()
        };
        let plain = {
            let mut mind = setting.mind(101);
            unseen(&plan, &mut mind, 101).unwrap()
        };
        assert_eq!(lived(Arm::Experienced), plain);
        assert_eq!(lived(Arm::Newborn), plain);
    }
}
