//! The rules of the world: energy, eating, hazards and sleep.
//!
//! Pure state machine: `Sim::step` takes an action and returns what happened.
//! No I/O, no clocks.

use std::fmt;
use std::num::{NonZeroU32, NonZeroU64};

use serde::{Deserialize, Serialize};

use crate::body::{Action, Observation};
use crate::rng::Rng;
use crate::world::{Cell, Grid, Layout, Pos};

/// Energy economics. All costs are per step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Physiology {
    pub max_energy: u32,
    pub start_energy: u32,
    /// Paid every step, whatever the action.
    pub basal_cost: u32,
    /// Extra cost of trying to move (paid even when bumping a wall).
    pub move_cost: u32,
    /// Extra cost of stepping onto a hazard.
    pub hazard_cost: u32,
    pub food_value: u32,
}

impl Default for Physiology {
    fn default() -> Self {
        Self {
            max_energy: 100,
            start_energy: 50,
            basal_cost: 1,
            move_cost: 1,
            hazard_cost: 10,
            food_value: 25,
        }
    }
}

/// Where food grows back after it is eaten.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Regrowth {
    /// At once, on a random empty square (phases 0-2).
    #[default]
    Anywhere,
    /// On the same square, `delay` steps later, like a bush: food has places
    /// worth remembering.
    InPlace { delay: u64 },
}

/// Seasons (docs/seasons, card #1708): the grid's rows are cut into `bands`
/// equal horizontal bands, and food grows only in the season's band. Every
/// `length` steps the season turns: the band moves one south, wrapping from
/// the bottom to the top; the old band's food withers and the new band gets
/// fresh bushes on random squares. The rule is the same in every world; the
/// apprentice is never told the season (D16).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seasons {
    pub bands: NonZeroU32,
    pub length: NonZeroU64,
}

impl Seasons {
    /// The band in season at step `t`.
    pub fn band(self, t: u64) -> u32 {
        ((t / self.length.get()) % u64::from(self.bands.get())) as u32
    }

    /// Whether the season turns as step `t` begins (never at 0).
    pub fn turns_at(self, t: u64) -> bool {
        t > 0 && t.is_multiple_of(self.length.get())
    }

    /// The rows of `band` in a grid `height` rows tall: `[from, to)`.
    pub fn rows(self, band: u32, height: i32) -> (i32, i32) {
        let n = i64::from(self.bands.get());
        let cut = |b: i64| (b * i64::from(height) / n) as i32;
        (cut(i64::from(band)), cut(i64::from(band) + 1))
    }
}

/// Full world configuration.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub layout: Layout,
    pub physiology: Physiology,
    #[serde(default)]
    pub regrowth: Regrowth,
    /// `None` is every world before seasons, byte for byte (D30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seasons: Option<Seasons>,
}

/// What an action did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Moved,
    Bumped,
    Hurt,
    Ate,
    /// Tried to eat where there is no food.
    AteNothing,
    Rested,
    Cried,
}

/// Result of one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub event: Event,
    /// Energy after the step (after any respawn).
    pub energy: u32,
    /// Energy hit zero: the agent slept and woke at its start square.
    /// Its knowledge is untouched; only time was lost.
    pub slept: bool,
}

/// Why a world could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimError {
    NoRoomForAgent,
    /// More season bands than the grid has rows: some band would be empty.
    BandsOverRows,
}

impl fmt::Display for SimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimError::NoRoomForAgent => write!(f, "no empty square to start the agent on"),
            SimError::BandsOverRows => write!(f, "more season bands than grid rows"),
        }
    }
}

impl std::error::Error for SimError {}

/// A running world with one apprentice in it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sim {
    config: Config,
    grid: Grid,
    start: Pos,
    pos: Pos,
    energy: u32,
    t: u64,
    rng: Rng,
    /// Eaten food squares waiting to grow back, with the step they are due.
    #[serde(default)]
    regrowing: Vec<(Pos, u64)>,
}

impl Sim {
    /// Generates a world from `seed` and places the agent on an empty square.
    /// In a seasons world the generated food is moved into the first band
    /// before the agent is placed.
    pub fn new(config: Config, seed: u64) -> Result<Self, SimError> {
        let mut rng = Rng::new(seed);
        let mut grid = Grid::generate(&config.layout, &mut rng);
        if let Some(seasons) = config.seasons {
            if i64::from(seasons.bands.get()) > i64::from(grid.height()) {
                return Err(SimError::BandsOverRows);
            }
            for p in grid.positions_of(Cell::Food) {
                grid.set(p, Cell::Empty);
            }
            let rows = seasons.rows(0, grid.height());
            sow(&mut grid, rows, config.layout.food_count, None, &mut rng);
        }
        Self::with_grid(config, grid, rng)
    }

    /// Uses a given grid; the agent starts on a random empty square.
    pub fn with_grid(config: Config, grid: Grid, mut rng: Rng) -> Result<Self, SimError> {
        let start = rng
            .pick(&grid.positions_of(Cell::Empty))
            .ok_or(SimError::NoRoomForAgent)?;
        Ok(Self::with_start(config, grid, start, rng))
    }

    /// Uses a given grid and wake square, which is cleared if it held
    /// anything.
    pub fn with_start(config: Config, mut grid: Grid, start: Pos, rng: Rng) -> Self {
        grid.set(start, Cell::Empty);
        let energy = config.physiology.start_energy;
        Self {
            config,
            grid,
            start,
            pos: start,
            energy,
            t: 0,
            rng,
            regrowing: Vec::new(),
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Changes costs and gains from the next step on (docs/dials); energy
    /// now is kept, capped at the new maximum.
    pub fn set_physiology(&mut self, physiology: Physiology) {
        self.energy = self.energy.min(physiology.max_energy);
        self.config.physiology = physiology;
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    pub fn pos(&self) -> Pos {
        self.pos
    }

    /// The square the agent wakes on after sleep.
    pub fn start(&self) -> Pos {
        self.start
    }

    pub fn energy(&self) -> u32 {
        self.energy
    }

    /// Steps taken so far.
    pub fn t(&self) -> u64 {
        self.t
    }

    /// What the agent senses right now.
    pub fn observe(&self) -> Observation {
        let offset = self.pos.shift(-self.start.x, -self.start.y);
        Observation::sense(&self.grid, self.pos, self.energy, offset)
    }

    /// Applies one action and advances time.
    pub fn step(&mut self, action: Action) -> Outcome {
        let (event, cost, gain) = match action {
            Action::Rest => (Event::Rested, 0, 0),
            Action::Eat => self.eat(),
            Action::Move(dir) => self.walk(self.pos.step(dir)),
            Action::Cry(_) => (Event::Cried, 0, 0),
        };
        let phys = &self.config.physiology;
        let total_cost = i64::from(phys.basal_cost) + i64::from(cost);
        let energy = i64::from(self.energy) - total_cost + i64::from(gain);
        self.energy = energy.clamp(0, i64::from(phys.max_energy)) as u32;
        self.t += 1;

        let slept = self.energy == 0;
        if slept {
            self.pos = self.start;
            self.energy = phys.start_energy;
        }
        self.turn_season();
        self.regrow();
        Outcome {
            event,
            energy: self.energy,
            slept,
        }
    }

    /// Someone else feeds the agent `gain` energy, up to its maximum.
    /// Returns what it actually got.
    pub fn feed(&mut self, gain: u32) -> u32 {
        let before = self.energy;
        self.energy = self
            .energy
            .saturating_add(gain)
            .min(self.config.physiology.max_energy);
        self.energy - before
    }

    /// Moves `count` walls to random empty squares, never onto the agent or
    /// its wake square. Returns how many moved (fewer if walls or room ran out).
    pub fn move_walls(&mut self, count: usize) -> usize {
        let mut moved = 0;
        for _ in 0..count {
            let Some(from) = self.rng.pick(&self.grid.positions_of(Cell::Wall)) else {
                break;
            };
            let room: Vec<Pos> = self
                .grid
                .positions_of(Cell::Empty)
                .into_iter()
                .filter(|&p| p != self.pos && p != self.start)
                .collect();
            let Some(to) = self.rng.pick(&room) else {
                break;
            };
            self.grid.set(from, Cell::Empty);
            self.grid.set(to, Cell::Wall);
            moved += 1;
        }
        moved
    }

    /// Moves every food square (grown or regrowing) to a random empty square
    /// that held none before, never under the agent. Returns how many moved.
    pub fn move_food(&mut self) -> usize {
        let mut old = self.grid.positions_of(Cell::Food);
        for &p in &old {
            self.grid.set(p, Cell::Empty);
        }
        old.extend(self.regrowing.drain(..).map(|(p, _)| p));
        let mut moved = 0;
        for _ in &old {
            let room: Vec<Pos> = self
                .grid
                .positions_of(Cell::Empty)
                .into_iter()
                .filter(|p| *p != self.pos && !old.contains(p))
                .collect();
            let Some(to) = self.rng.pick(&room) else {
                break;
            };
            self.grid.set(to, Cell::Food);
            moved += 1;
        }
        moved
    }

    /// Returns `(event, extra cost, gain)`.
    fn eat(&mut self) -> (Event, u32, u32) {
        if self.grid.get(self.pos) != Cell::Food {
            return (Event::AteNothing, 0, 0);
        }
        self.grid.set(self.pos, Cell::Empty);
        match self.config.regrowth {
            Regrowth::Anywhere => {
                self.grid.place_randomly(Cell::Food, &mut self.rng);
            }
            // A delay too long to count to saturates: the bush never comes back.
            Regrowth::InPlace { delay } => {
                let due = self.t.saturating_add(1).saturating_add(delay);
                self.regrowing.push((self.pos, due));
            }
        }
        (Event::Ate, 0, self.config.physiology.food_value)
    }

    /// The band in season now, in a seasons world.
    pub fn band(&self) -> Option<u32> {
        self.config.seasons.map(|s| s.band(self.t))
    }

    /// At a season's turn, the food withers (grown and regrowing) and the
    /// new band is sown afresh, never under the agent.
    fn turn_season(&mut self) {
        let Some(seasons) = self.config.seasons else {
            return;
        };
        if !seasons.turns_at(self.t) {
            return;
        }
        for p in self.grid.positions_of(Cell::Food) {
            self.grid.set(p, Cell::Empty);
        }
        self.regrowing.clear();
        let rows = seasons.rows(seasons.band(self.t), self.grid.height());
        let count = self.config.layout.food_count;
        sow(&mut self.grid, rows, count, Some(self.pos), &mut self.rng);
    }

    /// Grows back due food on empty squares the agent is not standing on.
    fn regrow(&mut self) {
        let (t, pos, grid) = (self.t, self.pos, &mut self.grid);
        self.regrowing.retain(|&(p, due)| {
            let ready = due <= t && p != pos && grid.get(p) == Cell::Empty;
            if ready {
                grid.set(p, Cell::Food);
            }
            !ready
        });
    }

    /// Returns `(event, extra cost, gain)`.
    fn walk(&mut self, to: Pos) -> (Event, u32, u32) {
        let phys = &self.config.physiology;
        match self.grid.get(to) {
            Cell::Wall => (Event::Bumped, phys.move_cost, 0),
            Cell::Hazard => {
                self.pos = to;
                // Saturating is exact: energy fits a u32, so a cost of
                // u32::MAX already takes all of it.
                (
                    Event::Hurt,
                    phys.move_cost.saturating_add(phys.hazard_cost),
                    0,
                )
            }
            Cell::Empty | Cell::Food => {
                self.pos = to;
                (Event::Moved, phys.move_cost, 0)
            }
        }
    }
}

/// Puts up to `count` food on random empty squares in rows `[from, to)`,
/// never on `spare`. Returns how many were sown.
fn sow(
    grid: &mut Grid,
    (from, to): (i32, i32),
    count: usize,
    spare: Option<Pos>,
    rng: &mut Rng,
) -> usize {
    let mut sown = 0;
    for _ in 0..count {
        let room: Vec<Pos> = grid
            .positions_of(Cell::Empty)
            .into_iter()
            .filter(|p| (from..to).contains(&p.y) && Some(*p) != spare)
            .collect();
        let Some(p) = rng.pick(&room) else {
            break;
        };
        grid.set(p, Cell::Food);
        sown += 1;
    }
    sown
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Dir;

    /// 3×1 corridor: agent at x=0, then `middle`, then `right`.
    fn corridor(middle: Cell, right: Cell) -> Sim {
        let mut g = Grid::empty(3, 1);
        g.set(Pos { x: 1, y: 0 }, middle);
        g.set(Pos { x: 2, y: 0 }, right);
        let mut sim = Sim::with_grid(Config::default(), g, Rng::new(0)).expect("room");
        sim.start = Pos { x: 0, y: 0 };
        sim.pos = sim.start;
        sim
    }

    #[test]
    fn rest_pays_basal_only() {
        let mut sim = corridor(Cell::Empty, Cell::Empty);
        let out = sim.step(Action::Rest);
        assert_eq!((out.event, out.energy), (Event::Rested, 49));
    }

    #[test]
    fn bumping_a_wall_costs_and_stays_put() {
        let mut sim = corridor(Cell::Wall, Cell::Empty);
        let out = sim.step(Action::Move(Dir::East));
        assert_eq!((out.event, out.energy, sim.pos().x), (Event::Bumped, 48, 0));
    }

    #[test]
    fn hazard_hurts_but_moves() {
        let mut sim = corridor(Cell::Hazard, Cell::Empty);
        let out = sim.step(Action::Move(Dir::East));
        assert_eq!((out.event, out.energy, sim.pos().x), (Event::Hurt, 38, 1));
    }

    #[test]
    fn food_regrows_in_place_after_the_delay_once_the_agent_leaves() {
        let mut sim = corridor(Cell::Food, Cell::Empty);
        sim.config.regrowth = Regrowth::InPlace { delay: 2 };
        sim.step(Action::Move(Dir::East));
        sim.step(Action::Eat);
        assert!(sim.grid().positions_of(Cell::Food).is_empty());
        sim.step(Action::Rest);
        sim.step(Action::Rest); // due, but the agent stands on it
        assert_eq!(sim.grid().get(Pos { x: 1, y: 0 }), Cell::Empty);
        sim.step(Action::Move(Dir::East));
        assert_eq!(sim.grid().get(Pos { x: 1, y: 0 }), Cell::Food);
    }

    #[test]
    fn the_largest_move_and_hazard_costs_empty_energy_without_overflow() {
        let mut sim = corridor(Cell::Hazard, Cell::Empty);
        sim.config.physiology.move_cost = u32::MAX;
        sim.config.physiology.hazard_cost = u32::MAX;
        let out = sim.step(Action::Move(Dir::East));
        assert_eq!(
            (out.event, out.slept),
            (Event::Hurt, true),
            "all energy spent"
        );
    }

    #[test]
    fn the_largest_bush_delay_never_regrows_and_does_not_overflow() {
        let mut sim = corridor(Cell::Food, Cell::Empty);
        sim.config.regrowth = Regrowth::InPlace { delay: u64::MAX };
        sim.step(Action::Move(Dir::East));
        sim.step(Action::Eat);
        assert_eq!(sim.regrowing, vec![(Pos { x: 1, y: 0 }, u64::MAX)]);
        sim.step(Action::Move(Dir::East));
        assert_eq!(sim.grid().get(Pos { x: 1, y: 0 }), Cell::Empty);
    }

    #[test]
    fn moving_food_takes_regrowing_bushes_along() {
        let mut sim = Sim::new(Config::default(), 3).expect("room");
        sim.config.regrowth = Regrowth::InPlace { delay: 50 };
        let food = sim.grid().positions_of(Cell::Food);
        sim.pos = food[0];
        sim.step(Action::Eat);
        assert_eq!(sim.move_food(), food.len());
        let after = sim.grid().positions_of(Cell::Food);
        assert_eq!(after.len(), food.len());
        assert!(after.iter().all(|p| !food.contains(p)));
        for _ in 0..60 {
            sim.step(Action::Rest);
        }
        assert_eq!(sim.grid().positions_of(Cell::Food).len(), food.len());
    }

    #[test]
    fn eating_gains_energy_and_food_regrows_elsewhere() {
        let mut sim = corridor(Cell::Food, Cell::Empty);
        sim.step(Action::Move(Dir::East));
        let out = sim.step(Action::Eat);
        assert_eq!((out.event, out.energy), (Event::Ate, 72));
        assert_eq!(sim.grid().positions_of(Cell::Food).len(), 1);
        assert_ne!(sim.grid().get(sim.pos()), Cell::Food);
    }

    #[test]
    fn eating_nothing_is_wasted_time() {
        let mut sim = corridor(Cell::Empty, Cell::Empty);
        let out = sim.step(Action::Eat);
        assert_eq!((out.event, out.energy), (Event::AteNothing, 49));
    }

    #[test]
    fn energy_caps_at_max() {
        let mut sim = corridor(Cell::Empty, Cell::Empty);
        sim.grid.set(sim.pos, Cell::Food);
        sim.energy = 99;
        assert_eq!(sim.step(Action::Eat).energy, 100);
    }

    #[test]
    fn zero_energy_sleeps_and_respawns() {
        let mut sim = corridor(Cell::Empty, Cell::Empty);
        sim.step(Action::Move(Dir::East));
        sim.energy = 1;
        let out = sim.step(Action::Rest);
        assert!(out.slept);
        assert_eq!((sim.pos(), out.energy), (Pos { x: 0, y: 0 }, 50));
    }

    #[test]
    fn moving_walls_keeps_their_count_and_spares_the_agent() {
        let mut sim = Sim::new(Config::default(), 3).expect("room");
        let before = sim.grid().positions_of(Cell::Wall);
        let moved = sim.move_walls(before.len());
        let after = sim.grid().positions_of(Cell::Wall);
        assert_eq!((moved, after.len()), (before.len(), before.len()));
        assert_ne!(before, after);
        assert_ne!(sim.grid().get(sim.pos()), Cell::Wall);
        assert_ne!(sim.grid().get(sim.start()), Cell::Wall);
    }

    #[test]
    fn moving_walls_on_a_wall_free_grid_moves_none() {
        let mut sim = corridor(Cell::Empty, Cell::Empty);
        assert_eq!(sim.move_walls(3), 0);
    }

    #[test]
    fn moving_food_keeps_the_count_and_uses_new_squares() {
        let mut sim = Sim::new(Config::default(), 4).expect("room");
        let before = sim.grid().positions_of(Cell::Food);
        assert_eq!(sim.move_food(), before.len());
        let after = sim.grid().positions_of(Cell::Food);
        assert_eq!(after.len(), before.len());
        assert!(after.iter().all(|p| !before.contains(p) && *p != sim.pos()));
    }

    fn seasons(bands: u32, length: u64) -> Option<Seasons> {
        Some(Seasons {
            bands: NonZeroU32::new(bands).expect("bands"),
            length: NonZeroU64::new(length).expect("length"),
        })
    }

    fn seasonal(bands: u32, length: u64) -> Config {
        Config {
            regrowth: Regrowth::InPlace { delay: 30 },
            seasons: seasons(bands, length),
            ..Config::default()
        }
    }

    fn food_rows(sim: &Sim) -> Vec<i32> {
        sim.grid()
            .positions_of(Cell::Food)
            .iter()
            .map(|p| p.y)
            .collect()
    }

    #[test]
    fn bands_cut_the_rows_evenly_and_move_south_wrapping() {
        let s = seasons(3, 10).expect("seasons");
        assert_eq!(
            [s.rows(0, 12), s.rows(1, 12), s.rows(2, 12)],
            [(0, 4), (4, 8), (8, 12)]
        );
        assert_eq!(
            [s.band(0), s.band(9), s.band(10), s.band(25), s.band(30)],
            [0, 0, 1, 2, 0]
        );
        assert!(!s.turns_at(0) && s.turns_at(10) && !s.turns_at(11));
    }

    #[test]
    fn a_seasons_world_starts_with_all_its_food_in_the_first_band() {
        for seed in 0..20 {
            let sim = Sim::new(seasonal(3, 10), seed).expect("room");
            let rows = food_rows(&sim);
            assert_eq!(rows.len(), 5, "seed {seed}");
            assert!(rows.iter().all(|&y| y < 4), "seed {seed}: {rows:?}");
            assert_eq!(sim.band(), Some(0));
        }
    }

    #[test]
    fn at_each_turn_the_old_food_withers_and_the_next_band_is_sown_fresh() {
        let mut sim = Sim::new(seasonal(3, 10), 7).expect("room");
        sim.pos = sim.grid().positions_of(Cell::Food)[0];
        sim.step(Action::Eat); // one bush regrowing in band 0
        for band in [1, 2, 0] {
            let before = sim.grid().positions_of(Cell::Food);
            while sim.band() != Some(band) {
                sim.step(Action::Rest);
            }
            let rows = food_rows(&sim);
            let (from, to) = seasons(3, 10).expect("seasons").rows(band, 12);
            assert_eq!(rows.len(), 5, "band {band}");
            assert!(
                rows.iter().all(|y| (from..to).contains(y)),
                "band {band}: {rows:?}"
            );
            assert!(sim.regrowing.is_empty());
            assert_ne!(before, sim.grid().positions_of(Cell::Food));
        }
    }

    #[test]
    fn a_turn_never_sows_under_the_agent() {
        for seed in 0..30 {
            let mut sim = Sim::new(seasonal(12, 1), seed).expect("room");
            for _ in 0..24 {
                sim.step(Action::Rest);
                assert_ne!(sim.grid().get(sim.pos()), Cell::Food, "seed {seed}");
            }
        }
    }

    #[test]
    fn more_bands_than_rows_is_refused() {
        assert_eq!(Sim::new(seasonal(13, 10), 0), Err(SimError::BandsOverRows));
    }

    #[test]
    fn a_world_without_seasons_prints_no_seasons_field() {
        let json = serde_json::to_string(&Config::default()).expect("json");
        assert!(!json.contains("seasons"), "{json}");
        let back: Config = serde_json::from_str(&json).expect("parse");
        assert_eq!(back, Config::default());
    }

    #[test]
    fn full_grid_has_no_room() {
        let mut g = Grid::empty(1, 1);
        g.set(Pos { x: 0, y: 0 }, Cell::Wall);
        assert_eq!(
            Sim::with_grid(Config::default(), g, Rng::new(0)),
            Err(SimError::NoRoomForAgent)
        );
    }
}
