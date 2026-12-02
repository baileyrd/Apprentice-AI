//! The caregiver loop (docs/caregiver, card #1598): the body's needs, the
//! cry, and a caregiver that answers it slowly and without knowing why.
//!
//! The apprentice is born with an urge to cry when a need is high. Nothing
//! tells it that crying brings help: it must learn that from what follows,
//! against a control where no one ever comes.
//!
//! The caregiver (D51) hears only that a cry came and which variant. After
//! a random delay it tries a remedy: feeding (energy) or soothing (clears
//! discomfort). It keeps its own tally of which remedy stopped which
//! variant, so cries for different needs can come to be told apart. It
//! never names, foretells or teaches (D44 ruling 1).
//!
//! Needs reuse existing mechanics (D44 ruling 2): hunger is energy below
//! the setpoint; discomfort is a lingering level raised by the existing
//! `Hurt` and `Bumped` events. Distress (Nano's "holy terror cry", D53)
//! rises with every unanswered cry and fades slowly, even after relief.

use crate::agent::Agent;
use crate::body::{Action, Needs};
use crate::rng::Rng;
use crate::sim::{Config, Event, Sim, SimError};

/// Innate cry variants.
pub const CRIES: u8 = 2;
/// Energy the apprentice aims to stay at (`Drives::setpoint`).
pub const SETPOINT: f64 = 80.0;
/// Discomfort from stepping onto a hazard, and from bumping a wall.
pub const HURT: f64 = 0.5;
pub const BUMP: f64 = 0.1;
/// Share of discomfort left after each step.
pub const DISCOMFORT_KEEP: f64 = 0.95;
/// Distress from each cry not yet answered; share left after each step.
pub const DISTRESS_RISE: f64 = 0.15;
pub const DISTRESS_KEEP: f64 = 0.99;
/// The caregiver's delay, in steps, drawn evenly from this range.
pub const DELAY: (u64, u64) = (5, 15);
/// Energy a feed gives.
pub const FEED: u32 = 30;
/// Steps without a cry after a remedy for it to count as having worked.
pub const QUIET: u64 = 5;

/// Who answers cries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    /// Comes after a delay and picks the remedy from its tally per variant.
    Attentive,
    /// Never comes: the control for learning that a cry brings help.
    Ignoring,
    /// Comes after a delay but picks a remedy at random, deaf to the
    /// variant: the control for telling cries apart.
    Blind,
}

/// What a caregiver can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Remedy {
    Feed,
    Soothe,
}

const REMEDIES: [Remedy; 2] = [Remedy::Feed, Remedy::Soothe];

/// The body's lingering states.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Body {
    discomfort: f64,
    distress: f64,
}

impl Body {
    /// One step passed with `event`; `unanswered` if it cried (help, if
    /// any, comes only later).
    fn feel(&mut self, event: Event, unanswered: bool) {
        self.discomfort *= DISCOMFORT_KEEP;
        self.distress *= DISTRESS_KEEP;
        self.discomfort += match event {
            Event::Hurt => HURT,
            Event::Bumped => BUMP,
            _ => 0.0,
        };
        if unanswered {
            self.distress += DISTRESS_RISE;
        }
        self.discomfort = self.discomfort.min(1.0);
        self.distress = self.distress.min(1.0);
    }

    fn needs(&self, energy: u32) -> Needs {
        Needs {
            hunger: hunger(energy),
            discomfort: self.discomfort,
            distress: self.distress,
        }
    }
}

/// Energy below the setpoint, in [0, 1].
pub fn hunger(energy: u32) -> f64 {
    ((SETPOINT - f64::from(energy)) / SETPOINT).clamp(0.0, 1.0)
}

/// The caregiver's state.
#[derive(Debug, Clone, PartialEq)]
struct Carer {
    arm: Arm,
    rng: Rng,
    /// When it will come, and for which variant.
    due: Option<(u64, u8)>,
    /// A remedy it tried, for which variant, and when.
    watching: Option<(u8, Remedy, u64)>,
    /// Per variant and remedy: tries, and tries after which crying stopped.
    tally: [[(u32, u32); 2]; CRIES as usize],
}

impl Carer {
    fn new(arm: Arm, seed: u64) -> Self {
        Self {
            arm,
            rng: Rng::new(seed ^ 0xCA2E_61BE_5EED_0001),
            due: None,
            watching: None,
            tally: [[(0, 0); 2]; CRIES as usize],
        }
    }

    /// Whether someone is on the way.
    fn coming(&self) -> bool {
        self.due.is_some()
    }

    /// Hears a cry of `variant` at step `t`.
    fn hear(&mut self, variant: u8, t: u64) {
        if let Some((v, remedy, _)) = self.watching.take() {
            self.score(v, remedy, false);
        }
        if self.arm == Arm::Ignoring || self.coming() {
            return;
        }
        let span = (DELAY.1 - DELAY.0 + 1) as usize;
        let delay = DELAY.0 + self.rng.below(span) as u64;
        self.due = Some((t + delay, variant));
    }

    /// The remedy it comes with at step `t`, if it comes now.
    fn arrive(&mut self, t: u64) -> Option<Remedy> {
        if let Some((v, remedy, at)) = self.watching
            && t >= at + QUIET
        {
            self.score(v, remedy, true);
            self.watching = None;
        }
        let (when, variant) = self.due?;
        if t < when {
            return None;
        }
        self.due = None;
        let remedy = self.pick(variant);
        self.watching = Some((variant, remedy, t));
        Some(remedy)
    }

    fn pick(&mut self, variant: u8) -> Remedy {
        if self.arm == Arm::Blind {
            return REMEDIES[self.rng.below(2)];
        }
        let odds = |&(tries, stops): &(u32, u32)| f64::from(stops + 1) / f64::from(tries + 2);
        let [feed, soothe] = self.tally[usize::from(variant)].each_ref().map(odds);
        match feed.total_cmp(&soothe) {
            std::cmp::Ordering::Greater => Remedy::Feed,
            std::cmp::Ordering::Less => Remedy::Soothe,
            std::cmp::Ordering::Equal => REMEDIES[self.rng.below(2)],
        }
    }

    fn score(&mut self, variant: u8, remedy: Remedy, stopped: bool) {
        let i = REMEDIES.iter().position(|&r| r == remedy).unwrap_or(0);
        let cell = &mut self.tally[usize::from(variant)][i];
        cell.0 += 1;
        cell.1 += u32::from(stopped);
    }
}

/// One step of a raised life.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    /// Needs it felt when it chose.
    pub needs: Needs,
    pub action: Action,
    pub energy: u32,
    pub slept: bool,
    /// What the caregiver did after this step.
    pub tended: Option<Remedy>,
}

/// Lives `steps` steps in a world from `config` and `seed`, with `arm`
/// answering its cries. Returns every step.
pub fn raise<A: Agent>(
    agent: &mut A,
    config: Config,
    seed: u64,
    steps: usize,
    arm: Arm,
) -> Result<Vec<Moment>, SimError> {
    let mut sim = Sim::new(config, seed)?;
    let mut carer = Carer::new(arm, seed);
    let mut body = Body::default();
    let mut moments = Vec::with_capacity(steps);
    agent.sense(body.needs(sim.energy()));
    for _ in 0..steps {
        let needs = body.needs(sim.energy());
        let action = agent.act(&sim.observe());
        let mut outcome = sim.step(action);
        let t = sim.t();
        let cried = matches!(action, Action::Cry(_));
        if let Action::Cry(v) = action {
            carer.hear(v, t);
        }
        body.feel(outcome.event, cried);
        let tended = carer.arrive(t);
        match tended {
            Some(Remedy::Feed) => {
                sim.feed(FEED);
                outcome.energy = sim.energy();
            }
            Some(Remedy::Soothe) => body.discomfort = 0.0,
            None => {}
        }
        agent.sense(body.needs(sim.energy()));
        agent.feel(&outcome);
        if tended.is_some() {
            agent.tended();
        }
        moments.push(Moment {
            needs,
            action,
            energy: outcome.energy,
            slept: outcome.slept,
            tended,
        });
    }
    Ok(moments)
}

/// Need above which a step counts as needy.
pub const NEEDY: f64 = 0.3;

/// What a life showed, over its last quarter.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Report {
    /// Share of needy steps it cried on.
    pub cry_rate: f64,
    /// Bits shared by which need was larger and which variant it cried,
    /// over its cries.
    pub bits: f64,
    /// Cries, needy steps, sleeps, meals from the caregiver.
    pub cries: u32,
    pub needy: u32,
    pub sleeps: u32,
    pub fed: u32,
    /// Mean steps from the first cry of a spell to a remedy; NaN if none.
    pub wait: f64,
    pub mean_energy: f64,
    /// Cries over the whole life.
    pub life_cries: u32,
}

/// Reads a life's last quarter.
pub fn report(moments: &[Moment]) -> Report {
    let tail = &moments[moments.len() - moments.len() / 4..];
    let mut r = Report {
        life_cries: moments
            .iter()
            .filter(|m| matches!(m.action, Action::Cry(_)))
            .count() as u32,
        ..Report::default()
    };
    let mut joint = [[0u32; CRIES as usize]; 2];
    let mut waits = vec![];
    let mut spell: Option<usize> = None;
    let mut energy = 0.0;
    for (i, m) in tail.iter().enumerate() {
        let needy = m.needs.need() > NEEDY;
        r.needy += u32::from(needy);
        r.sleeps += u32::from(m.slept);
        energy += f64::from(m.energy);
        if let Action::Cry(v) = m.action {
            r.cries += 1;
            let larger = usize::from(m.needs.discomfort > m.needs.hunger);
            joint[larger][usize::from(v)] += 1;
            spell.get_or_insert(i);
            if needy {
                r.cry_rate += 1.0;
            }
        }
        if let Some(remedy) = m.tended {
            r.fed += u32::from(remedy == Remedy::Feed);
            if let Some(start) = spell.take() {
                waits.push((i - start) as f64);
            }
        }
    }
    r.cry_rate = if r.needy == 0 {
        0.0
    } else {
        r.cry_rate / f64::from(r.needy)
    };
    r.bits = mutual_information(&joint);
    r.wait = if waits.is_empty() {
        f64::NAN
    } else {
        waits.iter().sum::<f64>() / waits.len() as f64
    };
    r.mean_energy = energy / tail.len().max(1) as f64;
    r
}

/// Mutual information, in bits, of a table of counts.
pub fn mutual_information<const R: usize, const C: usize>(joint: &[[u32; C]; R]) -> f64 {
    let n: f64 = joint.iter().flatten().map(|&c| f64::from(c)).sum();
    if n == 0.0 {
        return 0.0;
    }
    let rows: Vec<f64> = joint
        .iter()
        .map(|r| r.iter().map(|&c| f64::from(c)).sum())
        .collect();
    let cols: Vec<f64> = (0..C)
        .map(|j| joint.iter().map(|r| f64::from(r[j])).sum())
        .collect();
    let mut bits = 0.0;
    for (i, row) in joint.iter().enumerate() {
        for (j, &c) in row.iter().enumerate() {
            if c == 0 {
                continue;
            }
            let p = f64::from(c) / n;
            bits += p * (p / (rows[i] / n * cols[j] / n)).log2();
        }
    }
    bits.max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Observation;
    use crate::sim::Outcome;

    /// Cries variant 0 on every step and keeps what it hears.
    #[derive(Default)]
    struct Wailer {
        needs: Vec<Needs>,
        tended: u32,
        felt: Vec<Outcome>,
    }

    impl Agent for Wailer {
        fn act(&mut self, _obs: &Observation) -> Action {
            Action::Cry(0)
        }
        fn feel(&mut self, outcome: &Outcome) {
            self.felt.push(*outcome);
        }
        fn sense(&mut self, needs: Needs) {
            self.needs.push(needs);
        }
        fn tended(&mut self) {
            self.tended += 1;
        }
    }

    fn life(arm: Arm, steps: usize) -> (Wailer, Vec<Moment>) {
        let mut w = Wailer::default();
        let m = raise(&mut w, crate::life::bushes(), 101, steps, arm).expect("world");
        (w, m)
    }

    #[test]
    fn unanswered_cries_escalate_into_distress() {
        let (w, _) = life(Arm::Ignoring, 10);
        let distress: Vec<f64> = w.needs.iter().map(|n| n.distress).collect();
        assert!(distress.windows(2).all(|p| p[1] >= p[0]), "{distress:?}");
        assert!(distress[3] > distress[2]);
        assert!(distress[distress.len() - 1] > 0.9);
        assert_eq!(w.tended, 0);
    }

    #[test]
    fn distress_outlasts_relief() {
        let mut body = Body::default();
        for _ in 0..8 {
            body.feel(Event::Cried, true);
        }
        let peak = body.distress;
        for _ in 0..20 {
            body.feel(Event::Rested, false);
        }
        assert!(body.distress > 0.8 * peak, "{} vs {peak}", body.distress);
    }

    #[test]
    fn the_caregiver_comes_after_a_delay() {
        let (w, m) = life(Arm::Attentive, 40);
        let first = m.iter().position(|m| m.tended.is_some()).expect("came");
        // The first cry is heard after step 1, so it comes at step 1 + delay.
        assert!(
            (DELAY.0 as usize..=DELAY.1 as usize).contains(&first),
            "{first}"
        );
        assert!(w.tended > 0);
    }

    #[test]
    fn feeding_shows_in_what_it_feels() {
        let mut w = Wailer::default();
        let m = raise(&mut w, crate::life::bushes(), 101, 200, Arm::Attentive).expect("world");
        let fed = m
            .iter()
            .position(|m| m.tended == Some(Remedy::Feed))
            .expect("fed once");
        // Crying costs 1 a step, like resting; a feed lifts energy above the step before.
        assert!(w.felt[fed].energy > w.felt[fed - 1].energy);
    }

    #[test]
    fn the_ignoring_caregiver_never_comes_and_sleep_saves_it() {
        let (w, m) = life(Arm::Ignoring, 200);
        assert_eq!(w.tended, 0);
        assert!(
            m.iter().any(|m| m.slept),
            "energy runs out as sleep, never death"
        );
    }

    #[test]
    fn hurts_and_bumps_raise_discomfort_that_fades() {
        let mut body = Body::default();
        body.feel(Event::Hurt, false);
        assert_eq!(body.discomfort, HURT);
        body.feel(Event::Bumped, false);
        assert!((body.discomfort - (HURT * DISCOMFORT_KEEP + BUMP)).abs() < 1e-12);
        body.feel(Event::Moved, false);
        assert!(body.discomfort < HURT * DISCOMFORT_KEEP + BUMP);
    }

    #[test]
    fn an_attentive_caregiver_learns_which_remedy_stops_a_variant() {
        let mut c = Carer::new(Arm::Attentive, 1);
        for _ in 0..5 {
            c.score(1, Remedy::Soothe, true);
            c.score(1, Remedy::Feed, false);
        }
        assert!((0..20).all(|_| c.pick(1) == Remedy::Soothe));
    }

    #[test]
    fn a_blind_caregiver_ignores_its_tally() {
        let mut c = Carer::new(Arm::Blind, 1);
        for _ in 0..5 {
            c.score(1, Remedy::Soothe, true);
        }
        let feeds = (0..200).filter(|_| c.pick(1) == Remedy::Feed).count();
        assert!((60..140).contains(&feeds), "{feeds}");
    }

    #[test]
    fn mutual_information_bounds() {
        assert_eq!(mutual_information(&[[5, 5], [5, 5]]), 0.0);
        assert!((mutual_information(&[[10, 0], [0, 10]]) - 1.0).abs() < 1e-12);
        assert_eq!(mutual_information(&[[0, 0], [0, 0]]), 0.0);
    }
}
