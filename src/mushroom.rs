//! A reward-gated fast learner in the mushroom-body pattern (docs/mushroom,
//! card #1600): a sparse code that keeps look-alike inputs apart, and a
//! one-shot update that depresses only the active units' weights, only when
//! the reward signal fires. Local (D2): each weight reads its own unit's
//! activity, its own value and the broadcast reward.
//!
//! A cue-choice task and four arms (the current kind-keyed rule, a dense
//! local readout, the mushroom, and an oracle table). In the grid it is a
//! region behind the routing table, off by default ([`Wired`], D86); no
//! default changes (D1, D30).

use crate::body::Observation;
use crate::facing::{FEATURES, NOISE};
use crate::model::{KINDS, kind};
use crate::neuromod::{Neuromod, Sensitivity, learn};
use crate::rng::Rng;

/// The two cues: they share 6 of 8 features and differ on the last 2.
const R: [f64; FEATURES] = [1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0];
const L: [f64; FEATURES] = [1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0];
/// Presentations of each cue in the frozen test.
pub const TRIALS: usize = 20;

fn cue(i: usize) -> &'static [f64; FEATURES] {
    if i == 0 { &R } else { &L }
}

/// A prototype plus Gaussian noise.
fn present(proto: &[f64; FEATURES], rng: &mut Rng) -> Vec<f64> {
    proto.iter().map(|p| p + NOISE * gaussian(rng)).collect()
}

fn gaussian(rng: &mut Rng) -> f64 {
    let (a, b) = (1.0 - rng.unit(), rng.unit());
    (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
}

/// The mushroom's shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Kenyon units.
    pub units: usize,
    /// Units active at once.
    pub active: usize,
    /// Features each unit reads.
    pub fan_in: usize,
}

/// The sparse learner.
#[derive(Debug, Clone, PartialEq)]
pub struct Mushroom {
    shape: Shape,
    /// Per unit: the features it reads and their signs.
    reads: Vec<Vec<(usize, f64)>>,
    approach: Vec<f64>,
    avoid: Vec<f64>,
}

impl Mushroom {
    /// Random fixed projection of the cue task's features from `seed`;
    /// both readouts start at 1.
    pub fn new(shape: Shape, seed: u64) -> Self {
        Self::over(shape, FEATURES, seed)
    }

    /// Random fixed projection of `features` inputs from `seed`; both
    /// readouts start at 1.
    pub fn over(shape: Shape, features: usize, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let reads = (0..shape.units)
            .map(|_| {
                let mut chosen: Vec<usize> = vec![];
                while chosen.len() < shape.fan_in.min(features) {
                    let f = rng.below(features);
                    if !chosen.contains(&f) {
                        chosen.push(f);
                    }
                }
                chosen
                    .into_iter()
                    .map(|f| (f, if rng.chance(0.5) { 1.0 } else { -1.0 }))
                    .collect()
            })
            .collect();
        Self {
            shape,
            reads,
            approach: vec![1.0; shape.units],
            avoid: vec![1.0; shape.units],
        }
    }

    /// The units active for `x`: the `active` with the largest response.
    pub fn code(&self, x: &[f64]) -> Vec<usize> {
        let mut response: Vec<(usize, f64)> = self
            .reads
            .iter()
            .enumerate()
            .map(|(u, r)| (u, r.iter().map(|&(f, s)| s * x[f]).sum()))
            .collect();
        response.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        response.truncate(self.shape.active);
        response.into_iter().map(|(u, _)| u).collect()
    }

    /// Approach drive for `x`, in [−1, 1]: 0 when untrained.
    pub fn drive(&self, x: &[f64]) -> f64 {
        let (a, v) = self.code(x).iter().fold((0.0, 0.0), |s, &u| {
            (s.0 + self.approach[u], s.1 + self.avoid[u])
        });
        (a - v) / (a + v).max(f64::MIN_POSITIVE)
    }

    /// Learns from `reward` after approaching `x`, at `rate`. A positive
    /// reward depresses the avoid weights of the active units, a negative one
    /// their approach weights; zero changes nothing.
    pub fn learn(&mut self, x: &[f64], reward: f64, rate: f64, gain: f64) {
        if reward == 0.0 {
            return;
        }
        let on = self.code(x);
        let weights = if reward > 0.0 {
            &mut self.avoid
        } else {
            &mut self.approach
        };
        for u in on {
            let w = &mut weights[u];
            let trace = *w;
            learn(w, rate, gain, reward.abs(), trace);
            *w = w.max(0.0);
        }
    }
}

/// Features of the grid percept: the 3×3 view, one-hot per square.
pub const VIEW_FEATURES: usize = 9 * KINDS;

/// The grid percept (D86): the view, one-hot per square, walls included.
pub fn percept(obs: &Observation) -> Vec<f64> {
    let mut x = vec![0.0; VIEW_FEATURES];
    for (i, &cell) in obs.view.iter().enumerate() {
        x[i * KINDS + kind(cell)] = 1.0;
    }
    x
}

/// What the mushroom learns from after a tried `Eat` (docs/mushroom-felt,
/// D87). Either is divided by `Drives::scale`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Teach {
    /// The broadcast valence forecast error (D86).
    Forecast,
    /// The energy felt, as the valence slot sees it (D87).
    Felt,
}

/// How the mushroom is wired into the grid apprentice (D86).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wiring {
    pub shape: Shape,
    /// Scale of its approach drive in the `Eat` option's value.
    pub weight: f64,
    /// Seed of the fixed projection; the caller's, never the apprentice's rng.
    pub seed: u64,
    /// What it learns from; `Forecast` by default (D86).
    pub teach: Teach,
}

impl Wiring {
    /// #1600's tuned shape, not re-tuned for the grid; weight 1.0; taught
    /// by the forecast error (D86). The seed is the life seed mixed as the
    /// standalone task mixes it.
    pub fn new(life_seed: u64) -> Self {
        Self {
            shape: Shape {
                units: 5_000,
                active: 250,
                fan_in: 3,
            },
            weight: 1.0,
            seed: life_seed ^ 0x6b65_6e79,
            teach: Teach::Forecast,
        }
    }
}

/// A mushroom for a life of any seed: what it learns from and its weight;
/// the shape and seed are `Wiring::new`'s (docs/mushroom-felt, D88).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Graft {
    pub teach: Teach,
    pub weight: f64,
}

impl Graft {
    /// The default mushroom: taught from felt help, weight 1.0, the arm
    /// judged on 2701-2900 and 2901-3100 (D88, D92); on by default (D94).
    pub const FELT: Self = Self {
        teach: Teach::Felt,
        weight: 1.0,
    };

    /// The wiring for a life on `life_seed`.
    pub fn wiring(self, life_seed: u64) -> Wiring {
        Wiring {
            teach: self.teach,
            weight: self.weight,
            ..Wiring::new(life_seed)
        }
    }
}

/// The mushroom as a grid region: the learner and the view it last coded
/// for eating.
#[derive(Debug, Clone, PartialEq)]
pub struct Wired {
    pub wiring: Wiring,
    pub learner: Mushroom,
    /// The percept seen when `Eat` was last scored; `None` if not coded.
    seen: Option<Vec<f64>>,
}

impl Wired {
    /// A fresh learner from `wiring`.
    pub fn new(wiring: Wiring) -> Self {
        Self {
            wiring,
            learner: Mushroom::over(wiring.shape, VIEW_FEATURES, wiring.seed),
            seen: None,
        }
    }

    /// Codes `obs` for eating here, or forgets the last code if the view
    /// does not reach it.
    pub fn see(&mut self, obs: Option<&Observation>) {
        self.seen = obs.map(percept);
    }

    /// Weighted approach drive for eating at what it saw; 0 if not coded.
    pub fn approach(&self) -> f64 {
        self.seen
            .as_ref()
            .map_or(0.0, |x| self.wiring.weight * self.learner.drive(x))
    }

    /// Learns from `reward` after eating at what it saw. Nothing if it saw
    /// nothing or the reward is 0.
    pub fn learn(&mut self, reward: f64, rate: f64) {
        if let Some(x) = &self.seen {
            self.learner.learn(x, reward, rate, 1.0);
        }
    }

    /// Both readouts, approach then avoid.
    pub fn weights(&self) -> (&[f64], &[f64]) {
        (&self.learner.approach, &self.learner.avoid)
    }
}

/// The arms of the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    /// The current rule: one slot per kind; both cues are one kind.
    Kind,
    /// A dense local delta readout on the raw features.
    Dense,
    /// The mushroom.
    Mushroom,
    /// A table keyed on the true cue id: a ceiling.
    Oracle,
}

/// One seed's result for an arm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trial {
    /// Approach rate on R, on L, and their difference.
    pub on_r: f64,
    pub on_l: f64,
    pub separation: f64,
}

/// Settings of the tuned parts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub shape: Shape,
    /// Each arm approaches when its drive beats this.
    pub threshold: f64,
}

/// The reward signal of one experience, through `Signals` (the gate).
fn gate(reward: f64) -> (f64, f64) {
    let mut n = Neuromod::new();
    n.outcome(reward);
    let s = n.signals();
    (s.reward, s.gain(&Sensitivity::default()))
}

/// One experience of R approached and rewarded, then `TRIALS` frozen
/// presentations of each cue.
pub fn run(arm: Arm, set: Settings, seed: u64) -> Trial {
    let mut rng = Rng::new(seed ^ 0x6d75_7368);
    let (reward, gain) = gate(1.0);
    let seen = present(&R, &mut rng);
    let mut dense = [0.0; FEATURES];
    let mut slot = [0.0; 2];
    let mut shroom = Mushroom::new(set.shape, seed ^ 0x6b65_6e79);
    match arm {
        Arm::Kind => slot[0] += reward - slot[0],
        Arm::Oracle => slot[0] += reward - slot[0],
        Arm::Dense => {
            let norm: f64 = seen.iter().map(|v| v * v).sum::<f64>().max(1e-9);
            let err = reward - dense.iter().zip(&seen).map(|(w, v)| w * v).sum::<f64>();
            for (w, v) in dense.iter_mut().zip(&seen) {
                *w += err * v / norm;
            }
        }
        Arm::Mushroom => shroom.learn(&seen, reward, 1.0, gain),
    }
    let mut rate = |i: usize| {
        let hits = (0..TRIALS)
            .filter(|_| {
                let x = present(cue(i), &mut rng);
                let drive = match arm {
                    Arm::Kind => slot[0],
                    Arm::Oracle => slot[i],
                    Arm::Dense => dense.iter().zip(&x).map(|(w, v)| w * v).sum::<f64>(),
                    Arm::Mushroom => shroom.drive(&x),
                };
                drive > set.threshold
            })
            .count();
        hits as f64 / TRIALS as f64
    };
    let (on_r, on_l) = (rate(0), rate(1));
    Trial {
        on_r,
        on_l,
        separation: on_r - on_l,
    }
}

/// Share of R's active units that L also activates, on noise-free cues, and
/// the same between two presentations of R.
pub fn overlap(shape: Shape, seed: u64) -> (f64, f64) {
    let m = Mushroom::new(shape, seed ^ 0x6b65_6e79);
    let mut rng = Rng::new(seed ^ 0x6f76);
    let share = |a: &[usize], b: &[usize]| {
        a.iter().filter(|u| b.contains(u)).count() as f64 / a.len().max(1) as f64
    };
    let r = m.code(&present(&R, &mut rng));
    let l = m.code(&present(&L, &mut rng));
    let r2 = m.code(&present(&R, &mut rng));
    (share(&r, &l), share(&r, &r2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape() -> Shape {
        Shape {
            units: 500,
            active: 25,
            fan_in: 3,
        }
    }

    fn x() -> Vec<f64> {
        present(&R, &mut Rng::new(1))
    }

    #[test]
    fn over_the_cue_features_is_new() {
        assert_eq!(
            Mushroom::over(shape(), FEATURES, 7),
            Mushroom::new(shape(), 7)
        );
    }

    #[test]
    fn the_percept_is_one_hot_per_square() {
        use crate::world::{Cell, Pos};
        let mut view = [Cell::Empty; 9];
        view[0] = Cell::Wall;
        view[Observation::CENTER] = Cell::Food;
        view[7] = Cell::Hazard;
        let obs = Observation {
            view,
            energy: 50,
            offset: Pos { x: 0, y: 0 },
        };
        let x = percept(&obs);
        assert_eq!(x.len(), VIEW_FEATURES);
        assert_eq!(x.iter().sum::<f64>(), 9.0);
        for (i, &cell) in obs.view.iter().enumerate() {
            assert_eq!(x[i * KINDS + kind(cell)], 1.0);
        }
    }

    #[test]
    fn untrained_has_no_drive() {
        let m = Mushroom::new(shape(), 1);
        assert_eq!(m.drive(&x()), 0.0);
    }

    #[test]
    fn only_active_units_change() {
        let mut m = Mushroom::new(shape(), 1);
        let before = m.clone();
        let on = m.code(&x());
        m.learn(&x(), 1.0, 1.0, 1.0);
        for u in 0..shape().units {
            let changed = m.avoid[u] != before.avoid[u];
            assert_eq!(changed, on.contains(&u), "unit {u}");
            assert_eq!(m.approach[u], before.approach[u]);
        }
    }

    #[test]
    fn a_graft_wires_as_new_but_for_teach_and_weight() {
        let g = Graft {
            teach: Teach::Felt,
            weight: 0.5,
        };
        let w = g.wiring(101);
        assert_eq!((w.teach, w.weight), (Teach::Felt, 0.5));
        assert_eq!(
            Wiring {
                teach: Teach::Forecast,
                weight: 1.0,
                ..w
            },
            Wiring::new(101)
        );
    }

    #[test]
    fn zero_reward_changes_nothing_bit_for_bit() {
        let mut m = Mushroom::new(shape(), 2);
        let before = m.clone();
        m.learn(&x(), 0.0, 1.0, 1.0);
        assert_eq!(m, before);
    }

    #[test]
    fn weights_stay_between_zero_and_one() {
        let mut m = Mushroom::new(shape(), 3);
        for t in 0..50 {
            let r = if t % 2 == 0 { 3.0 } else { -3.0 };
            m.learn(&x(), r, 1.0, 2.0);
        }
        assert!(
            m.approach
                .iter()
                .chain(&m.avoid)
                .all(|w| (0.0..=1.0).contains(w))
        );
    }

    #[test]
    fn a_negative_reward_depresses_approach() {
        let mut m = Mushroom::new(shape(), 4);
        m.learn(&x(), -1.0, 1.0, 1.0);
        assert!(m.drive(&x()) < -0.9, "{}", m.drive(&x()));
        let mut m = Mushroom::new(shape(), 4);
        m.learn(&x(), 1.0, 1.0, 1.0);
        assert!(m.drive(&x()) > 0.9);
    }

    #[test]
    fn silent_gain_is_exactly_one_through_the_gate() {
        assert_eq!(gate(1.0), (1.0, 1.0));
        assert_eq!(gate(0.0), (0.0, 1.0));
    }

    #[test]
    fn the_same_seed_gives_the_same_result() {
        let set = Settings {
            shape: shape(),
            threshold: 0.5,
        };
        assert_eq!(run(Arm::Mushroom, set, 9), run(Arm::Mushroom, set, 9));
    }

    #[test]
    fn the_kind_rule_cannot_tell_the_cues_apart() {
        let set = Settings {
            shape: shape(),
            threshold: 0.5,
        };
        assert!((0..20).all(|s| run(Arm::Kind, set, s).separation == 0.0));
    }

    #[test]
    fn the_oracle_separates_perfectly() {
        let set = Settings {
            shape: shape(),
            threshold: 0.5,
        };
        assert!((0..20).all(|s| run(Arm::Oracle, set, s).separation == 1.0));
    }

    #[test]
    fn a_gate_shut_mushroom_stays_at_zero() {
        let mut m = Mushroom::new(shape(), 5);
        m.learn(&x(), 0.0, 1.0, 1.0);
        let set = Settings {
            shape: shape(),
            threshold: 0.25,
        };
        let _ = set;
        assert_eq!(m.drive(&present(&L, &mut Rng::new(2))), 0.0);
    }
}
