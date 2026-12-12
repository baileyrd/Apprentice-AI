//! Phase 4 experiment: learn world A, then world B, then A again.
//!
//! One mind lives `phase` steps in world A, then `phase` steps in world B (a
//! different layout), then `phase` more in A, which it finds as it left it.
//! It is never told the world changed. The question is whether learning B
//! wiped out A (catastrophic forgetting) or whether A comes back fast.
//!
//! Rule, fixed before running: the time to learn a phase's world is the steps
//! from the phase's start until the believed map's structural accuracy (see
//! [`crate::adaptation::accuracy`]) reaches 95% of what it was at the end of
//! the first A phase. Savings is the second A time over the first.

use crate::adaptation::accuracy;
use crate::apprentice::Mind;
use crate::episode::{Step, Watch, run_agent};
use crate::metrics::{Metrics, Summary};
use crate::sim::{Config, Sim, SimError};

/// Share of the first phase's final accuracy that counts as learned.
pub const TARGET: f64 = 0.95;

/// What to run.
#[derive(Debug, Clone)]
pub struct Setup {
    pub config: Config,
    /// World A's seed; world B's is `seed + 1000`.
    pub seed: u64,
    /// Steps in each of the three phases.
    pub phase: usize,
}

/// Step-by-step record of one life.
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    pub surprise: Vec<f64>,
    /// Structural accuracy against the world it is in, after each step.
    pub map: Vec<f64>,
    /// Which of its own maps it used at each step, if it keeps several.
    pub maps: Vec<Option<usize>>,
    pub phase: usize,
    pub summary: Summary,
}

/// How long each phase took to learn, in steps from its start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Learning {
    pub target: f64,
    pub first_a: Option<usize>,
    pub b: Option<usize>,
    pub second_a: Option<usize>,
    /// Accuracy after the first step back in A.
    pub on_return: f64,
}

impl Learning {
    /// Second A time over first A time; `None` unless both were learned.
    pub fn savings(&self) -> Option<f64> {
        Some(self.second_a? as f64 / self.first_a?.max(1) as f64)
    }
}

/// Build the two worlds for a return trial. A stays paused during B.
pub fn worlds(config: &Config, seed: u64) -> Result<(Sim, Sim), SimError> {
    Ok((
        Sim::new(config.clone(), seed)?,
        Sim::new(config.clone(), seed.wrapping_add(1000))?,
    ))
}

/// Lives A, then B, then A.
pub fn run<M: Mind>(setup: &Setup, mind: &mut M) -> Result<Trace, SimError> {
    let (mut a, mut b) = worlds(&setup.config, setup.seed)?;
    let total = 3 * setup.phase;
    let mut record = Record {
        metrics: Metrics::default(),
        surprise: Vec::with_capacity(total),
        map: Vec::with_capacity(total),
        maps: Vec::with_capacity(total),
    };
    run_agent(&mut a, mind, &mut [], setup.phase, &mut record);
    run_agent(&mut b, mind, &mut [], setup.phase, &mut record);
    run_agent(&mut a, mind, &mut [], setup.phase, &mut record);
    Ok(Trace {
        surprise: record.surprise,
        map: record.map,
        maps: record.maps,
        phase: setup.phase,
        summary: record.metrics.summary(),
    })
}

/// What [`run`] writes down after each step.
struct Record {
    metrics: Metrics,
    surprise: Vec<f64>,
    map: Vec<f64>,
    maps: Vec<Option<usize>>,
}

impl<M: Mind> Watch<M> for Record {
    fn after(&mut self, mind: &M, sim: &Sim, step: &Step) {
        self.metrics.record(&step.outcome);
        self.surprise.push(mind.surprise());
        self.map.push(accuracy(sim, mind));
        self.maps.push(mind.map_in_use());
    }
}

/// Steps in world B spent on the map in use when A ended: the A/B mix-up.
pub fn mixed_up(trace: &Trace) -> usize {
    let p = trace.phase;
    let Some(a) = trace.maps[p - 1] else {
        return 0;
    };
    trace.maps[p..2 * p]
        .iter()
        .filter(|&&m| m == Some(a))
        .count()
}

/// Applies the learning rule to a trace.
pub fn learning(trace: &Trace) -> Learning {
    let p = trace.phase;
    let target = TARGET * trace.map[p - 1];
    let reach = |start: usize| {
        trace.map[start..start + p]
            .iter()
            .position(|&v| v >= target)
            .map(|i| i + 1)
    };
    Learning {
        target,
        first_a: reach(0),
        b: reach(p),
        second_a: reach(2 * p),
        on_return: trace.map[2 * p],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apprentice::{Apprentice, Drives};
    use crate::memory::{Memory, Recall};
    use crate::model::Rates;

    fn trace(map: Vec<f64>, phase: usize) -> Trace {
        Trace {
            surprise: vec![0.0; map.len()],
            maps: vec![None; map.len()],
            map,
            phase,
            summary: Metrics::default().summary(),
        }
    }

    #[test]
    fn learning_times_count_from_each_phase_start() {
        let map = [
            vec![0.0, 0.5, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 0.96],
            vec![0.95, 1.0, 1.0, 1.0],
        ]
        .concat();
        let l = learning(&trace(map, 4));
        assert_eq!(l.target, 0.95);
        assert_eq!((l.first_a, l.b, l.second_a), (Some(3), Some(4), Some(1)));
        assert_eq!(l.on_return, 0.95);
        assert_eq!(l.savings(), Some(1.0 / 3.0));
    }

    #[test]
    fn mix_up_counts_b_steps_on_the_map_a_ended_with() {
        let mut t = trace(vec![0.0; 9], 3);
        t.maps = [0, 1, 1, 1, 2, 1, 1, 1, 1].map(Some).to_vec();
        assert_eq!(mixed_up(&t), 2);
        t.maps = vec![None; 9];
        assert_eq!(mixed_up(&t), 0);
    }

    #[test]
    fn a_world_never_relearned_has_no_savings() {
        let map = [vec![1.0; 3], vec![1.0; 3], vec![0.5; 3]].concat();
        let l = learning(&trace(map, 3));
        assert_eq!((l.second_a, l.savings()), (None, None));
    }

    #[test]
    fn memory_brings_world_a_back_faster_than_relearning_it() {
        let setup = Setup {
            config: Config::default(),
            seed: 3,
            phase: 1_500,
        };
        let plain = &mut Apprentice::new(Drives::default(), Rates::default(), 3);
        let memory = Memory::new(
            Rates::default(),
            Recall {
                replay_budget: None,
                ..Recall::default()
            },
        );
        let remembering = &mut Apprentice::with_model(Drives::default(), memory, 3);
        let p = learning(&run(&setup, plain).expect("room"));
        let m = learning(&run(&setup, remembering).expect("room"));
        assert_eq!(remembering.model().contexts(), 2);
        let (Some(fast), Some(slow)) = (m.second_a, p.second_a) else {
            panic!("A was not relearned: {m:?} / {p:?}");
        };
        assert!(fast < slow, "memory {fast} vs plain {slow}");
    }
}
