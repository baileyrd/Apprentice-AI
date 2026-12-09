//! Curiosity as learning progress (docs/curiosity, card #444, D164, D165).
//!
//! The apprentice divides its own dead-reckoned frame into square blocks
//! (no world id, D16). Each viewed square's prediction error is charged to
//! its block and read through [`Progress`] against a base-rate control, so a
//! block of pure noise normalises to about 1 and shows no gain. A block's
//! *gain* is how far its normalised error fell between the last two
//! windows. Mastered blocks (flat and low) and noise blocks both gain
//! nothing; a block it is still learning gains the most.
//!
//! Off by default: only `Apprentice::curious` uses it.

use std::collections::HashMap;

use crate::model::{Belief, KINDS, error};
use crate::staging::{Progress, Rule};
use crate::world::{Cell, Pos};

/// Curiosity settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curiosity {
    /// Weight of one unit of gain in the planner's utility.
    pub weight: f64,
    /// Side of a block, in squares.
    pub block: i32,
    /// Windows, in observations of one block.
    pub rule: Rule,
}

impl Default for Curiosity {
    fn default() -> Self {
        Self {
            weight: 5.0,
            block: 4,
            rule: Rule {
                window: 40,
                check: 10,
                ..Rule::default()
            },
        }
    }
}

/// Progress per block, and the base rate it is measured against.
#[derive(Debug, Clone, PartialEq)]
pub struct Progression {
    set: Curiosity,
    blocks: HashMap<(i32, i32), Block>,
}

/// One block: its progress, and its own sightings per kind of square, so
/// its control is comparable across its two windows whatever is seen
/// elsewhere.
#[derive(Debug, Clone, PartialEq)]
struct Block {
    progress: Progress,
    seen: [f64; KINDS],
}

impl Block {
    /// The control: what a predictor that ignores the square would say.
    fn base(&self) -> Belief {
        let total: f64 = self.seen.iter().sum::<f64>() + KINDS as f64;
        let mut b = [0.0; KINDS];
        for (p, n) in b.iter_mut().zip(self.seen) {
            *p = (n + 1.0) / total;
        }
        b
    }
}

impl Progression {
    /// Starts with no sightings; rejects a block under 1 or a bad rule.
    pub fn new(set: Curiosity) -> Result<Self, String> {
        set.rule.validate()?;
        if set.block < 1 {
            return Err("block must be at least 1".into());
        }
        Ok(Self {
            set,
            blocks: HashMap::new(),
        })
    }

    fn key(&self, at: Pos) -> (i32, i32) {
        (
            at.x.div_euclid(self.set.block),
            at.y.div_euclid(self.set.block),
        )
    }

    /// Charges the prediction `error` made at `at` (sensed as `sensed`) to
    /// its block.
    pub fn saw(&mut self, at: Pos, err: f64, sensed: Cell) {
        let rule = self.set.rule;
        let b = self.blocks.entry(self.key(at)).or_insert_with(|| Block {
            progress: Progress::new(rule),
            seen: [0.0; KINDS],
        });
        b.progress.record(err, error(&b.base(), sensed));
        b.seen[crate::model::kind(sensed)] += 1.0;
    }

    /// Learning progress of the block holding `at`; 0 if it is unseen.
    pub fn gain(&self, at: Pos) -> f64 {
        self.blocks
            .get(&self.key(at))
            .map_or(0.0, |b| b.progress.gain())
    }

    /// The utility curiosity adds for `at`: weight times gain.
    pub fn bonus(&self, at: Pos) -> f64 {
        self.set.weight * self.gain(at)
    }

    /// Forgets all progress, as at birth.
    pub fn clear(&mut self) {
        self.blocks.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEARNABLE: Pos = Pos { x: 1, y: 1 };
    const NOISE: Pos = Pos { x: 9, y: 9 };

    fn progression() -> Progression {
        Progression::new(Curiosity::default()).unwrap()
    }

    /// A block whose error falls from 0.5 (the control's) to 0.0 over `n` sightings.
    fn learn(p: &mut Progression, at: Pos, n: usize) {
        for i in 0..n {
            let err = 0.5 * (1.0 - i as f64 / n as f64);
            p.saw(
                at,
                err,
                if i.is_multiple_of(2) {
                    Cell::Food
                } else {
                    Cell::Empty
                },
            );
        }
    }

    #[test]
    fn rejects_bad_settings() {
        let bad = Curiosity {
            block: 0,
            ..Curiosity::default()
        };
        assert!(Progression::new(bad).is_err());
    }

    #[test]
    fn blocks_follow_floor_division() {
        let p = progression();
        assert_eq!(p.key(Pos { x: -1, y: 0 }), (-1, 0));
        assert_eq!(p.key(Pos { x: 3, y: 4 }), (0, 1));
    }

    #[test]
    fn a_block_it_is_learning_gains_and_a_noise_block_does_not() {
        let mut p = progression();
        learn(&mut p, LEARNABLE, 100);
        // Noise: error as bad as the control, however long it looks.
        for i in 0..100usize {
            let sensed = if i.is_multiple_of(2) {
                Cell::Food
            } else {
                Cell::Empty
            };
            p.saw(NOISE, 0.5, sensed);
        }
        assert!(p.gain(LEARNABLE) > 0.0);
        assert_eq!(p.gain(NOISE), 0.0);
        assert!(p.bonus(LEARNABLE) > p.bonus(NOISE));
    }

    #[test]
    fn sightings_elsewhere_do_not_make_a_stationary_block_look_like_learning() {
        let mut p = progression();
        let alt = |i: usize| {
            if i.is_multiple_of(2) {
                Cell::Food
            } else {
                Cell::Empty
            }
        };
        let window = |p: &mut Progression| (0..40).for_each(|i| p.saw(NOISE, 0.5, alt(i)));
        window(&mut p);
        for _ in 0..10_000 {
            p.saw(LEARNABLE, 0.0, Cell::Empty);
        }
        window(&mut p);
        assert_eq!(p.gain(NOISE), 0.0);
    }

    #[test]
    fn a_mastered_block_gains_nothing() {
        let mut p = progression();
        learn(&mut p, LEARNABLE, 100);
        for i in 0..200usize {
            p.saw(
                LEARNABLE,
                0.0,
                if i.is_multiple_of(2) {
                    Cell::Food
                } else {
                    Cell::Empty
                },
            );
        }
        assert_eq!(p.gain(LEARNABLE), 0.0);
    }

    #[test]
    fn an_unseen_block_gains_nothing_and_clear_forgets() {
        let mut p = progression();
        assert_eq!(p.gain(LEARNABLE), 0.0);
        learn(&mut p, LEARNABLE, 100);
        p.clear();
        assert_eq!(p.gain(LEARNABLE), 0.0);
    }
}
