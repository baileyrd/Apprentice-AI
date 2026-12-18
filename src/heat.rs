//! The warmth learner (docs/fire, Q44): what a warmth level is worth to
//! enter or to rest in, learned from what moves and rests there felt like.
//! Local: one delta rule per level on its own error, no gradients. It keeps
//! the warmth it last felt at each square (squares have places; the fire
//! may move, so a memory older than `memory` steps counts as unfelt), and
//! learns the part of an outcome the plain valence does not already explain.
//! Warmth stays raw: no level means "fire" until a level has proved costly.

use std::collections::HashMap;

use crate::body::{Action, Observation};
use crate::world::Pos;

/// Warmth levels kept apart; stronger warmth counts as the last.
pub const LEVELS: usize = 8;

/// How the warmth learner learns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Warmth {
    /// Delta-rule rate per level.
    pub rate: f64,
    /// Steps a felt warmth is remembered for.
    pub memory: u64,
}

impl Warmth {
    /// Rate 0.1; a felt warmth lasts 150 steps.
    pub const TUNED: Self = Self {
        rate: 0.1,
        memory: 150,
    };
}

/// What it just tried, keyed by the warmth it counted on.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Try {
    Enter(usize),
    Rest(usize),
}

/// Warmth-keyed corrections to the valence of entering and resting.
#[derive(Debug, Clone, PartialEq)]
pub struct Heat {
    set: Warmth,
    felt: HashMap<Pos, (u8, u64)>,
    enter: [f64; LEVELS],
    rest: [f64; LEVELS],
    t: u64,
    tried: Option<Try>,
}

impl Heat {
    pub fn new(set: Warmth) -> Self {
        Self {
            set,
            felt: HashMap::new(),
            enter: [0.0; LEVELS],
            rest: [0.0; LEVELS],
            t: 0,
            tried: None,
        }
    }

    /// The warmth felt at `at` lately, as a level; 0 if unfelt or forgotten.
    pub fn level(&self, at: Pos) -> usize {
        match self.felt.get(&at) {
            Some(&(w, seen)) if self.t - seen <= self.set.memory => usize::from(w).min(LEVELS - 1),
            _ => 0,
        }
    }

    /// Remembers the warmth felt here now.
    pub fn see(&mut self, obs: &Observation) {
        self.t += 1;
        self.felt.insert(obs.offset, (obs.warmth, self.t));
    }

    /// Expected energy, beyond the plain valence, of entering `at`.
    pub fn entering(&self, at: Pos) -> f64 {
        self.enter[self.level(at)]
    }

    /// Expected energy, beyond the plain valence, of resting at `at`.
    pub fn resting(&self, at: Pos) -> f64 {
        self.rest[self.level(at)]
    }

    /// Notes what was chosen from `obs`; eating teaches nothing here.
    pub fn plan(&mut self, action: Action, obs: &Observation) {
        self.tried = match action {
            Action::Move(dir) => Some(Try::Enter(self.level(obs.offset.step(dir)))),
            Action::Rest => Some(Try::Rest(self.level(obs.offset))),
            Action::Eat | Action::Cry(_) => None,
        };
    }

    /// Learns from the energy `felt` over the step, of which the plain
    /// valence already `expected` some: the rest, plus what this level
    /// already adds, is the error.
    pub fn learn(&mut self, felt: f64, expected_enter: f64, expected_rest: f64) {
        let rate = self.set.rate;
        match self.tried.take() {
            Some(Try::Enter(l)) => {
                self.enter[l] += rate * (felt - expected_enter - self.enter[l]);
            }
            Some(Try::Rest(l)) => {
                self.rest[l] += rate * (felt - expected_rest - self.rest[l]);
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Cell, Dir};

    fn obs_at(x: i32, warmth: u8) -> Observation {
        Observation {
            view: [Cell::Empty; 9],
            energy: 50,
            offset: Pos { x, y: 0 },
            warmth,
        }
    }

    #[test]
    fn it_learns_that_entering_a_hot_level_costs_and_a_warm_one_pays() {
        let mut h = Heat::new(Warmth::TUNED);
        h.see(&obs_at(1, 3)); // east of 0 felt as 3
        h.see(&obs_at(-1, 1)); // west felt as 1
        for _ in 0..200 {
            h.plan(Action::Move(Dir::East), &obs_at(0, 2));
            h.learn(-21.0, -1.0, -1.0);
            h.plan(Action::Move(Dir::West), &obs_at(0, 2));
            h.learn(-1.0, -1.0, -1.0);
        }
        assert!(h.entering(Pos { x: 1, y: 0 }) < -15.0);
        assert!(h.entering(Pos { x: -1, y: 0 }).abs() < 0.5);
    }

    #[test]
    fn a_warmth_older_than_its_memory_counts_as_unfelt() {
        let mut h = Heat::new(Warmth {
            rate: 0.1,
            memory: 3,
        });
        h.see(&obs_at(1, 3));
        assert_eq!(h.level(Pos { x: 1, y: 0 }), 3);
        for _ in 0..4 {
            h.see(&obs_at(0, 0));
        }
        assert_eq!(h.level(Pos { x: 1, y: 0 }), 0);
    }

    #[test]
    fn eating_and_crying_teach_nothing() {
        let mut h = Heat::new(Warmth::TUNED);
        h.plan(Action::Eat, &obs_at(0, 0));
        h.learn(-50.0, 0.0, 0.0);
        assert_eq!(h, Heat::new(Warmth::TUNED));
    }
}
