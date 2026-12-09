//! The completion net: a prior for squares the map has never seen (card
//! #1189, D161). It reads what the map believes about a square's eight
//! neighbours, known or not, and predicts the square's kind, so long-term
//! memory flows back into what the apprentice expects of unseen ground
//! (a wall run along an edge goes on; open ground stays open).
//!
//! Local predictive-coding updates only (D2). It learns from first sightings,
//! the squares it is used for, and replaces the map's one global prior only
//! where the map knows nothing.

use std::num::NonZeroUsize;

use crate::model::{Belief, KINDS};
use crate::network::{Learning, Net};
use crate::world::Pos;

/// Squares around one.
const AROUND: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// Units per neighbour: its kind distribution, then a known flag.
const PER: usize = KINDS + 1;
/// Units the net sees.
const INPUTS: usize = AROUND.len() * PER;

/// Settling as in the other networks (docs/network).
const LEARNING: Learning = Learning::PredictiveCoding {
    rounds: 20,
    step: 0.2,
    precision: 100.0,
};

/// Size and rate of the net; off (`None` in `Recall`) by default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompletionNet {
    pub hidden: NonZeroUsize,
    pub rate: f64,
    pub seed: u64,
}

impl Default for CompletionNet {
    fn default() -> Self {
        Self {
            hidden: NonZeroUsize::MIN.saturating_add(15),
            rate: 0.03,
            seed: 0,
        }
    }
}

/// The net and how to read a square's surroundings.
#[derive(Debug, Clone, PartialEq)]
pub struct Completer {
    net: Net,
}

impl Completer {
    /// A fresh net.
    pub fn new(cfg: CompletionNet) -> Self {
        let size = |n: usize| NonZeroUsize::new(n).unwrap_or(NonZeroUsize::MIN);
        let sizes = [size(INPUTS), cfg.hidden, size(KINDS)];
        Self {
            net: Net::one_hidden(sizes, cfg.rate, LEARNING, cfg.seed),
        }
    }

    /// The squares whose beliefs `around` must supply, in order.
    pub fn neighbours(at: Pos) -> [Pos; 8] {
        AROUND.map(|(dx, dy)| at.shift(dx, dy))
    }

    fn input(around: &[Option<Belief>; 8]) -> Vec<f64> {
        around
            .iter()
            .flat_map(|b| {
                let mut u = vec![0.0; PER];
                if let Some(b) = b {
                    u[..KINDS].copy_from_slice(b);
                    u[KINDS] = 1.0;
                }
                u
            })
            .collect()
    }

    /// The kind distribution expected of a square with these neighbours
    /// (clipped and normalised; uniform if the net says nothing).
    pub fn predict(&self, around: &[Option<Belief>; 8]) -> Belief {
        let out = self.net.predict(&Self::input(around));
        let b: Belief = std::array::from_fn(|k| out.get(k).copied().unwrap_or(0.0).max(0.0));
        let sum: f64 = b.iter().sum();
        if sum <= 0.0 {
            return [1.0 / KINDS as f64; KINDS];
        }
        b.map(|p| p / sum)
    }

    /// A square with these neighbours turned out to be `target`.
    pub fn learn(&mut self, around: &[Option<Belief>; 8], target: &Belief) {
        self.net.learn(&Self::input(around), target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{kind, one_hot};
    use crate::world::Cell;

    #[test]
    fn learns_that_walls_run_on() {
        let mut c = Completer::new(CompletionNet::default());
        let wall = Some(one_hot(Cell::Wall));
        let empty = Some(one_hot(Cell::Empty));
        // Walls on the west and east: the middle is a wall.
        let in_wall = [None, None, None, wall, wall, None, None, None];
        let in_open = [None, None, None, empty, empty, None, None, None];
        for _ in 0..400 {
            c.learn(&in_wall, &one_hot(Cell::Wall));
            c.learn(&in_open, &one_hot(Cell::Empty));
        }
        assert!(c.predict(&in_wall)[kind(Cell::Wall)] > 0.8);
        assert!(c.predict(&in_open)[kind(Cell::Wall)] < 0.2);
    }

    #[test]
    fn prediction_is_a_distribution() {
        let c = Completer::new(CompletionNet::default());
        let b = c.predict(&[None; 8]);
        assert!((b.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    }
}
