//! Dials: the tuning settings a run is lived with, and changes to them
//! mid-life (card #445, D98).
//!
//! Only dials the code already has: stakes (energy costs and gains), the
//! curiosity drive, memory decay, and world difficulty. Every default is
//! today's default, so default dials live today's life exactly (D30).
//! Changing a default is a D1 change; this module only exposes them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::adaptation::BUSH_DELAY;
use crate::apprentice::Drives;
use crate::life::{Learner, Setting};
use crate::memory::Recall;
use crate::sim::{Config, Physiology, Regrowth, Sim};
use crate::world::Layout;

/// Every dial, at birth. Missing fields in a file take today's default.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dials {
    /// Stakes: energy paid per step, per move, for stepping on a hazard;
    /// gained per meal; the most it holds, and what it wakes with.
    pub basal_cost: u32,
    pub move_cost: u32,
    pub hazard_cost: u32,
    pub food_value: u32,
    pub max_energy: u32,
    pub start_energy: u32,
    /// Weight of curiosity against food, and the least rate at which an
    /// unseen square grows stale.
    pub curiosity: f64,
    pub revisit: f64,
    /// Memory: how fast unused map beliefs decay; how fast maps learn
    /// (fixed at birth, so it cannot be changed mid-life).
    pub decay: f64,
    pub consolidation: f64,
    /// World difficulty, from the next world on: hazards and walls per
    /// square, food squares, steps before an eaten bush grows back.
    pub hazard_density: f64,
    pub wall_density: f64,
    pub food_count: usize,
    pub bush_delay: u64,
}

impl Default for Dials {
    fn default() -> Self {
        let (phys, drives, recall, layout) = (
            Physiology::default(),
            Drives::default(),
            Recall::default(),
            Layout::default(),
        );
        Self {
            basal_cost: phys.basal_cost,
            move_cost: phys.move_cost,
            hazard_cost: phys.hazard_cost,
            food_value: phys.food_value,
            max_energy: phys.max_energy,
            start_energy: phys.start_energy,
            curiosity: drives.curiosity,
            revisit: drives.revisit,
            decay: recall.decay,
            consolidation: recall.consolidation,
            hazard_density: layout.hazard_density,
            wall_density: layout.wall_density,
            food_count: layout.food_count,
            bush_delay: BUSH_DELAY,
        }
    }
}

/// A dial that can be turned mid-life. `consolidation` is not one: it is
/// set when each map is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dial {
    BasalCost,
    MoveCost,
    HazardCost,
    FoodValue,
    MaxEnergy,
    StartEnergy,
    Curiosity,
    Revisit,
    Decay,
    HazardDensity,
    WallDensity,
    FoodCount,
    BushDelay,
}

/// Turn `dial` to `value` before life step `step` (counted from birth).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub step: usize,
    pub dial: Dial,
    pub value: f64,
}

/// A change as it was made: from what, to what.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Turned {
    pub step: usize,
    pub dial: Dial,
    pub from: f64,
    pub to: f64,
}

/// A value a dial cannot take; `dial` is `None` for `consolidation`, which
/// has no [`Dial`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BadValue {
    pub dial: Option<Dial>,
    pub value: f64,
}

impl fmt::Display for BadValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.dial {
            Some(dial) => write!(f, "{dial:?} cannot be {}", self.value),
            None => write!(f, "consolidation cannot be {}", self.value),
        }
    }
}

impl std::error::Error for BadValue {}

/// A whole number for a count dial, or the error.
fn whole<T: TryFrom<u64>>(dial: Dial, value: f64) -> Result<T, BadValue> {
    let bad = BadValue {
        dial: Some(dial),
        value,
    };
    if value < 0.0 || value.fract() != 0.0 || !value.is_finite() {
        return Err(bad);
    }
    T::try_from(value as u64).map_err(|_| bad)
}

/// A share from 0 to 1, or the error.
fn share(dial: Dial, value: f64) -> Result<f64, BadValue> {
    if (0.0..=1.0).contains(&value) {
        Ok(value)
    } else {
        Err(BadValue {
            dial: Some(dial),
            value,
        })
    }
}

/// A non-negative rate or weight, or the error.
fn rate(dial: Dial, value: f64) -> Result<f64, BadValue> {
    if value >= 0.0 && value.is_finite() {
        Ok(value)
    } else {
        Err(BadValue {
            dial: Some(dial),
            value,
        })
    }
}

impl Dials {
    /// What `dial` is set to now.
    pub fn get(&self, dial: Dial) -> f64 {
        match dial {
            Dial::BasalCost => f64::from(self.basal_cost),
            Dial::MoveCost => f64::from(self.move_cost),
            Dial::HazardCost => f64::from(self.hazard_cost),
            Dial::FoodValue => f64::from(self.food_value),
            Dial::MaxEnergy => f64::from(self.max_energy),
            Dial::StartEnergy => f64::from(self.start_energy),
            Dial::Curiosity => self.curiosity,
            Dial::Revisit => self.revisit,
            Dial::Decay => self.decay,
            Dial::HazardDensity => self.hazard_density,
            Dial::WallDensity => self.wall_density,
            Dial::FoodCount => self.food_count as f64,
            Dial::BushDelay => self.bush_delay as f64,
        }
    }

    /// These dials with `dial` turned to `value`.
    pub fn with(mut self, dial: Dial, value: f64) -> Result<Self, BadValue> {
        match dial {
            Dial::BasalCost => self.basal_cost = whole(dial, value)?,
            Dial::MoveCost => self.move_cost = whole(dial, value)?,
            Dial::HazardCost => self.hazard_cost = whole(dial, value)?,
            Dial::FoodValue => self.food_value = whole(dial, value)?,
            Dial::MaxEnergy => self.max_energy = whole(dial, value)?,
            Dial::StartEnergy => self.start_energy = whole(dial, value)?,
            Dial::Curiosity => self.curiosity = rate(dial, value)?,
            Dial::Revisit => self.revisit = share(dial, value)?,
            Dial::Decay => self.decay = share(dial, value)?,
            Dial::HazardDensity => self.hazard_density = share(dial, value)?,
            Dial::WallDensity => self.wall_density = share(dial, value)?,
            Dial::FoodCount => self.food_count = whole(dial, value)?,
            Dial::BushDelay => self.bush_delay = whole(dial, value)?,
        }
        // It cannot wake with more energy than it can hold.
        if self.start_energy > self.max_energy {
            return Err(BadValue {
                dial: Some(dial),
                value,
            });
        }
        Ok(self)
    }

    /// Checks every dial as a change to it would be checked.
    pub fn check(self) -> Result<Self, BadValue> {
        const ALL: [Dial; 13] = [
            Dial::BasalCost,
            Dial::MoveCost,
            Dial::HazardCost,
            Dial::FoodValue,
            Dial::MaxEnergy,
            Dial::StartEnergy,
            Dial::Curiosity,
            Dial::Revisit,
            Dial::Decay,
            Dial::HazardDensity,
            Dial::WallDensity,
            Dial::FoodCount,
            Dial::BushDelay,
        ];
        ALL.iter()
            .try_fold(self, |d, &dial| d.with(dial, d.get(dial)))?;
        if !(0.0..=1.0).contains(&self.consolidation) {
            return Err(BadValue {
                dial: None,
                value: self.consolidation,
            });
        }
        Ok(self)
    }

    fn physiology(&self) -> Physiology {
        Physiology {
            max_energy: self.max_energy,
            start_energy: self.start_energy,
            basal_cost: self.basal_cost,
            move_cost: self.move_cost,
            hazard_cost: self.hazard_cost,
            food_value: self.food_value,
        }
    }

    /// `base` with the dials' drives and memory set; anything else kept.
    pub fn setting(&self, base: Setting) -> Setting {
        Setting {
            recall: Recall {
                decay: self.decay,
                consolidation: self.consolidation,
                ..base.recall
            },
            drives: Drives {
                curiosity: self.curiosity,
                revisit: self.revisit,
                ..base.drives
            },
            ..base
        }
    }

    /// A world like `base` under these dials: costs, layout, and the bush
    /// delay where food grows back in place.
    pub fn world(&self, base: Config) -> Config {
        let regrowth = match base.regrowth {
            Regrowth::InPlace { .. } => Regrowth::InPlace {
                delay: self.bush_delay,
            },
            other => other,
        };
        Config {
            layout: Layout {
                hazard_density: self.hazard_density,
                wall_density: self.wall_density,
                food_count: self.food_count,
                ..base.layout
            },
            physiology: self.physiology(),
            regrowth,
            seasons: base.seasons,
        }
    }

    /// Makes the change in a life under way: stakes and drives at once
    /// (in `sim`, if a world is being lived), world difficulty when the
    /// next world is built (by [`Dials::world`]).
    pub fn turn(
        &mut self,
        change: Change,
        mind: &mut Learner,
        sim: Option<&mut Sim>,
    ) -> Result<Turned, BadValue> {
        let from = self.get(change.dial);
        *self = self.with(change.dial, change.value)?;
        if let Some(sim) = sim {
            sim.set_physiology(self.physiology());
        }
        let drives = mind.drives_mut();
        drives.curiosity = self.curiosity;
        drives.revisit = self.revisit;
        mind.model_mut().set_decay(self.decay);
        Ok(Turned {
            step: change.step,
            dial: change.dial,
            from,
            to: self.get(change.dial),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Action;
    use crate::life::bushes;
    use crate::world::Dir;

    #[test]
    fn default_dials_are_todays_defaults() {
        let base = Setting::from(Recall::default());
        assert_eq!(Dials::default().setting(base), base);
        assert_eq!(Dials::default().world(bushes()), bushes());
        assert_eq!(Dials::default().check(), Ok(Dials::default()));
    }

    #[test]
    fn a_file_names_only_the_dials_it_changes() {
        let d: Dials = serde_json::from_str(r#"{"hazard_cost": 30}"#).expect("parses");
        assert_eq!(d.hazard_cost, 30);
        assert_eq!(d.move_cost, Dials::default().move_cost);
        assert!(serde_json::from_str::<Dials>(r#"{"stakes": 3}"#).is_err());
    }

    #[test]
    fn bad_values_are_refused() {
        let d = Dials::default();
        assert!(d.with(Dial::HazardCost, -1.0).is_err());
        assert!(d.with(Dial::HazardCost, 2.5).is_err());
        assert!(d.with(Dial::Decay, 1.5).is_err());
        assert!(d.with(Dial::Curiosity, f64::NAN).is_err());
        assert!(
            d.with(Dial::MaxEnergy, 20.0).is_err(),
            "wakes above its maximum"
        );
        assert!(d.with(Dial::StartEnergy, 101.0).is_err());
        assert_eq!(d.with(Dial::Curiosity, 0.0).map(|d| d.curiosity), Ok(0.0));
    }

    #[test]
    fn the_largest_accepted_costs_and_delay_run_without_overflow() {
        let top = Dials {
            move_cost: u32::MAX,
            hazard_cost: u32::MAX,
            bush_delay: u64::MAX,
            ..Dials::default()
        };
        assert_eq!(top.check(), Ok(top), "accepted from the start");
        let mut turned = Dials::default();
        let base = Setting::from(Recall::default());
        let mut mind = turned.setting(base).mind(1);
        let mut sim = Sim::new(Dials::default().world(bushes()), 1).expect("world");
        for (dial, value) in [
            (Dial::MoveCost, u32::MAX as f64),
            (Dial::HazardCost, u32::MAX as f64),
            (Dial::BushDelay, u64::MAX as f64),
        ] {
            let change = Change {
                step: 0,
                dial,
                value,
            };
            turned
                .turn(change, &mut mind, Some(&mut sim))
                .expect("accepted as a turn");
        }
        assert_eq!(turned, top);
        let mut sim = Sim::new(top.world(bushes()), 1).expect("world");
        let moves = [Dir::North, Dir::East, Dir::South, Dir::West];
        for i in 0..2_000 {
            let act = if i % 3 == 0 {
                Action::Eat
            } else {
                Action::Move(moves[i / 3 % 4])
            };
            sim.step(act);
        }
    }

    #[test]
    fn a_turn_reaches_the_world_and_the_mind() {
        let mut dials = Dials::default();
        let base = Setting::from(Recall::default());
        let mut mind = dials.setting(base).mind(1);
        let mut sim = Sim::new(dials.world(bushes()), 1).expect("world");
        let change = Change {
            step: 10,
            dial: Dial::HazardCost,
            value: 30.0,
        };
        let turned = dials
            .turn(change, &mut mind, Some(&mut sim))
            .expect("valid");
        assert_eq!((turned.from, turned.to), (10.0, 30.0));
        assert_eq!(sim.config().physiology.hazard_cost, 30);
        let curious = Change {
            step: 10,
            dial: Dial::Curiosity,
            value: 0.0,
        };
        dials
            .turn(curious, &mut mind, Some(&mut sim))
            .expect("valid");
        assert_eq!(mind.drives_mut().curiosity, 0.0);
    }
}
