//! Neuromodulators: four signals every region can hear, and the shared
//! three-factor learning rule (docs/neuromod, card #1597).
//!
//! The signals are labels for a role in the engine (D19), not feelings:
//! reward (dopamine) is a signed forecast error, alarm (noradrenaline) is
//! surprise above its usual level, bonding (oxytocin) is the caregiver's
//! response, stress (cortisol) builds slowly while a need goes unmet.
//!
//! The shared rule moves a weight by `rate × gain × signal × trace`: its own
//! eligibility trace, its unit's learning signal and a gain from the
//! broadcast signals. All local (D2). Silent signals give a gain of exactly
//! 1.0, the plain rule.

/// How fast the usual level of surprise follows surprise.
pub const ALARM_RATE: f64 = 0.01;
/// How fast stress climbs toward a higher need.
pub const STRESS_RISE: f64 = 0.02;
/// How fast stress falls toward a lower need: slower than it rises.
pub const STRESS_FALL: f64 = 0.005;
/// Share of the bonding pulse left after each step.
pub const BOND_KEEP: f64 = 0.9;

/// The four broadcast signals at one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Signals {
    /// Signed forecast error of the last outcome: positive when better
    /// than forecast, negative when worse, 0 when as forecast or none.
    pub reward: f64,
    /// Surprise above its usual level, never negative.
    pub alarm: f64,
    /// Caregiver present and responding: a pulse of 1.0 when tended,
    /// fading by [`BOND_KEEP`] a step. 0 with no caregiver.
    pub bonding: f64,
    /// Slow trace of unmet need, in [0, 1].
    pub stress: f64,
}

/// How strongly a learner's updates follow each signal.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sensitivity {
    pub reward: f64,
    pub alarm: f64,
    pub bonding: f64,
    pub stress: f64,
}

impl Signals {
    /// Learning-rate gain: `1 + Σ sensitivity · signal`. Exactly 1.0 when
    /// every signal is silent or every sensitivity is 0.
    pub fn gain(&self, s: &Sensitivity) -> f64 {
        1.0 + s.reward * self.reward
            + s.alarm * self.alarm
            + s.bonding * self.bonding
            + s.stress * self.stress
    }
}

/// Produces the signals from what the apprentice already computes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Neuromod {
    now: Signals,
    /// Usual level of surprise.
    usual_surprise: f64,
}

impl Neuromod {
    /// Silent, as at birth.
    pub fn new() -> Self {
        Self::default()
    }

    /// The signals now.
    pub fn signals(&self) -> Signals {
        self.now
    }

    /// A new step: `surprise` at what it sees, `need` in [0, 1] (hunger).
    /// Reward from the last step ends here.
    pub fn sense(&mut self, surprise: f64, need: f64) {
        self.now.reward = 0.0;
        self.now.bonding *= BOND_KEEP;
        self.now.alarm = (surprise - self.usual_surprise).max(0.0);
        self.usual_surprise += ALARM_RATE * (surprise - self.usual_surprise);
        let rate = if need > self.now.stress {
            STRESS_RISE
        } else {
            STRESS_FALL
        };
        self.now.stress += rate * (need - self.now.stress);
    }

    /// A caregiver tended to it.
    pub fn bond(&mut self) {
        self.now.bonding = 1.0;
    }

    /// Overwrites the signals, to test that nothing reads them.
    #[cfg(test)]
    pub fn set(&mut self, signals: Signals) {
        self.now = signals;
    }

    /// An outcome came out `error` from its forecast (`felt − forecast`).
    pub fn outcome(&mut self, error: f64) {
        self.now.reward = error;
    }
}

/// One step of an eligibility trace: keeps `keep` of the old trace and
/// takes in `input` (presynaptic activity times the unit's slope, already
/// scaled).
#[inline]
pub fn trace(e: &mut f64, keep: f64, input: f64) {
    *e = keep * *e + input;
}

/// The shared three-factor update: moves `w` down the learning `signal`
/// along its own `trace`, scaled by `rate` and the broadcast `gain`.
#[inline]
pub fn learn(w: &mut f64, rate: f64, gain: f64, signal: f64, trace: f64) {
    *w -= rate * gain * signal * trace;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(v: f64) -> Sensitivity {
        Sensitivity {
            reward: v,
            alarm: v,
            bonding: v,
            stress: v,
        }
    }

    #[test]
    fn silence_is_neutral_gain() {
        assert_eq!(Signals::default().gain(&all(3.0)), 1.0);
        let loud = Signals {
            reward: -2.0,
            alarm: 1.0,
            bonding: 0.5,
            stress: 0.7,
        };
        assert_eq!(loud.gain(&Sensitivity::default()), 1.0);
        assert!((loud.gain(&all(1.0)) - 1.2).abs() < 1e-12);
    }

    #[test]
    fn unit_gain_is_the_plain_rule_bit_for_bit() {
        let (rate, signal, e) = (0.0137, -0.731, 0.29);
        let mut a = 0.4;
        let mut b = 0.4;
        a -= rate * signal * e;
        learn(&mut b, rate, 1.0, signal, e);
        assert_eq!(a.to_bits(), b.to_bits());
    }

    #[test]
    fn reward_is_signed_and_lasts_one_step() {
        let mut n = Neuromod::new();
        n.outcome(3.0);
        assert_eq!(n.signals().reward, 3.0);
        n.sense(0.0, 0.0);
        assert_eq!(n.signals().reward, 0.0);
        n.outcome(-2.5);
        assert_eq!(n.signals().reward, -2.5);
        n.sense(0.0, 0.0);
        n.outcome(0.0);
        assert_eq!(n.signals().reward, 0.0);
    }

    #[test]
    fn alarm_fires_only_above_usual_surprise() {
        let mut n = Neuromod::new();
        for _ in 0..2_000 {
            n.sense(0.2, 0.0);
        }
        assert!(n.signals().alarm < 1e-6, "{:?}", n.signals());
        n.sense(1.0, 0.0);
        assert!((n.signals().alarm - 0.8).abs() < 1e-3);
        n.sense(0.0, 0.0);
        assert_eq!(n.signals().alarm, 0.0);
    }

    #[test]
    fn bonding_pulses_when_tended_and_fades() {
        let mut n = Neuromod::new();
        n.sense(0.0, 0.0);
        assert_eq!(n.signals().bonding, 0.0);
        n.bond();
        assert_eq!(n.signals().bonding, 1.0);
        n.sense(0.0, 0.0);
        assert!((n.signals().bonding - BOND_KEEP).abs() < 1e-12);
    }

    #[test]
    fn bonding_stays_silent_untended() {
        let mut n = Neuromod::new();
        for t in 0..100 {
            n.sense(f64::from(t % 3), f64::from(t % 2));
            n.outcome(1.0);
            assert_eq!(n.signals().bonding, 0.0);
        }
    }

    #[test]
    fn stress_follows_need() {
        let mut n = Neuromod::new();
        n.sense(0.0, 1.0);
        let first = n.signals().stress;
        assert!(first > 0.0 && first < 0.05);
        for _ in 0..1_000 {
            n.sense(0.0, 1.0);
        }
        assert!(n.signals().stress > 0.99);
        for _ in 0..5_000 {
            n.sense(0.0, 0.0);
        }
        assert!(n.signals().stress < 0.01);
    }

    #[test]
    fn stress_falls_slower_than_it_rises() {
        let steps = |from: f64, need: f64| {
            let mut n = Neuromod::new();
            n.now.stress = from;
            let mut k = 0;
            while (n.signals().stress - from).abs() < 0.4 {
                n.sense(0.0, need);
                k += 1;
            }
            k
        };
        let rise = steps(0.0, 1.0);
        let fall = steps(1.0, 0.0);
        assert!(fall > 3 * rise, "rise {rise}, fall {fall}");
    }

    #[test]
    fn trace_keeps_and_takes() {
        let mut e = 0.5;
        trace(&mut e, 0.9, 0.2);
        assert!((e - 0.65).abs() < 1e-12);
    }
}
