//! Growth: the apprentice's mind over a life, as snapshots for the mind
//! development timeline (card #446, D96).
//!
//! A [`Recorder`] is shown the mind after each step, by shared reference,
//! and never changes it: a watched life is the same life (D30). Every
//! [`EVERY`] steps it takes a [`Snapshot`] (the believed map and where each
//! belief comes from, the real world, memory's size and traffic); between
//! snapshots it notes each sleep or nap's consolidation and the firsts of
//! each world ([`Milestone`]).
//!
//! Labels say what the mind holds or did, never what it feels (D19).

use std::collections::HashSet;

use serde::Serialize;

use crate::body::{Observation, VIEW};
use crate::life::{
    BUSH_STEPS, Learner, RAISED, Setting, Stay, bushes, live_watched, raise_watched, test_offset,
};
use crate::memory::{Memory, Source};
use crate::model::{Belief, most_likely};
use crate::sim::{Event, Outcome, Sim, SimError};
use crate::world::{Cell, Pos};

/// Steps between snapshots.
pub const EVERY: usize = 25;
/// A world's map counts as settled once it has seen at least [`COVERED`] of
/// the grid's squares and believes at least [`SETTLED`] of those right.
pub const SETTLED: f64 = 0.9;
pub const COVERED: f64 = 0.5;

/// The mind at one moment. Square strings cover the grid plus a one-square
/// border, row by row.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Snapshot {
    /// Steps lived so far, over the whole life; firsts and consolidations
    /// count the same way.
    pub step: usize,
    pub world: usize,
    /// The world as it is: `.` `#` `*` `^`.
    pub real: String,
    /// Most likely kind per square; `?` if never seen.
    pub believed: String,
    /// Where each belief comes from: `p` pattern, `a` active memory, `d`
    /// diary, `m` map, `u` never seen.
    pub source: String,
    /// How sure, per square: `0` (uniform) to `9` (certain).
    pub sure: String,
    pub x: i32,
    pub y: i32,
    pub energy: u32,
    /// Share of the grid's squares seen in this world.
    pub coverage: f64,
    /// Share of seen grid squares believed right; `None` before any is seen.
    pub accuracy: Option<f64>,
    /// Sightings waiting in the diary for the next sleep.
    pub diary: usize,
    /// Maps made, and the one in use.
    pub maps: usize,
    pub active: usize,
    /// Since birth: sightings written to the diary, naps forced by a full
    /// diary, diary entries replayed into a map, samples patterns learned.
    pub written: u64,
    pub naps: u64,
    pub replayed: u64,
    pub taught: u64,
    /// Since birth.
    pub sleeps: u32,
    pub meals: u32,
    /// Wall bumps since the last snapshot.
    pub bumps: u32,
}

/// A step on which memory consolidated: a sleep (energy ran out), a nap
/// (diary full), or replay at rest; and what it moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Consolidation {
    pub step: usize,
    pub world: usize,
    pub nap: bool,
    /// Diary entries replayed into a map, and samples patterns learned.
    pub replayed: u64,
    pub taught: u64,
}

/// A first, auto-detected within one world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Milestone {
    FirstMeal,
    /// Ate again at a square it ate from earlier in this world.
    ReturnToFood,
    FirstSleep,
    /// First snapshot with at least [`COVERED`] of the grid seen and
    /// [`SETTLED`] of it believed right.
    MapSettled,
    /// Switched to a map it made earlier.
    RecalledOldMap,
    /// First [`EVERY`]-step stretch with no wall bump, after at least one
    /// bump in this world.
    NoBumps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct First {
    pub step: usize,
    pub world: usize,
    pub what: Milestone,
}

/// A watched life.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Growth {
    pub seed: u64,
    /// Squares per row and column, border included.
    pub width: i32,
    pub height: i32,
    pub every: usize,
    /// Each world's first step and name.
    pub worlds: Vec<(usize, &'static str)>,
    pub snapshots: Vec<Snapshot>,
    pub consolidations: Vec<Consolidation>,
    pub firsts: Vec<First>,
}

/// Per-world state behind the firsts.
#[derive(Debug, Default)]
struct Here {
    eaten: HashSet<Pos>,
    /// Grid squares that have been in view in this world.
    viewed: HashSet<Pos>,
    found: HashSet<Milestone>,
    bumped: bool,
}

/// Watches a life step by step. Holds no reference to the mind.
#[derive(Debug, Default)]
pub struct Recorder {
    t: usize,
    world: Option<usize>,
    here: Here,
    sleeps: u32,
    meals: u32,
    bumps: u32,
    active: usize,
    /// Maps made, after the last step.
    maps: usize,
    naps: u64,
    snapshots: Vec<Snapshot>,
    consolidations: Vec<Consolidation>,
    firsts: Vec<First>,
    /// Replayed and taught counts after the last step.
    traffic: (u64, u64),
}

impl Recorder {
    /// Shown the world's index, then what `live_watched` shows.
    pub fn watch(&mut self, world: usize, mind: &Learner, sim: &Sim, outcome: &Outcome, at: Pos) {
        if self.world != Some(world) {
            self.world = Some(world);
            self.here = Here::default();
        }
        let memory = mind.model();
        self.t += 1;
        self.view(sim, at);
        self.count(outcome, at);
        self.consolidate(memory, outcome);
        // A switch with no new map made is a recall of one made earlier.
        if memory.active() != self.active && memory.contexts() == self.maps {
            self.first(Milestone::RecalledOldMap);
        }
        self.active = memory.active();
        self.maps = memory.contexts();
        if self.t.is_multiple_of(EVERY) {
            self.snap(memory, sim, outcome);
        }
    }

    /// Notes the squares in view where it stood and where it stands now.
    /// Counts the 3x3 view the apprentice sensed at `at`, before acting.
    /// The destination's view is counted when it is sensed, on the next step.
    fn view(&mut self, sim: &Sim, at: Pos) {
        for i in 0..VIEW * VIEW {
            let (dx, dy) = Observation::view_delta(i);
            let p = at.shift(dx, dy);
            if sim.grid().in_bounds(p) {
                self.here.viewed.insert(p);
            }
        }
    }

    fn count(&mut self, outcome: &Outcome, at: Pos) {
        match outcome.event {
            Event::Ate => {
                self.meals += 1;
                self.first(Milestone::FirstMeal);
                if !self.here.eaten.insert(at) {
                    self.first(Milestone::ReturnToFood);
                }
            }
            Event::Bumped => {
                self.bumps += 1;
                self.here.bumped = true;
            }
            _ => {}
        }
        if outcome.slept {
            self.sleeps += 1;
            self.first(Milestone::FirstSleep);
        }
    }

    /// Notes a sleep or nap that happened this step, with what it moved.
    fn consolidate(&mut self, memory: &Memory, outcome: &Outcome) {
        let traffic = memory.traffic();
        let now = (traffic.replayed, traffic.taught);
        let nap = traffic.naps > self.naps;
        if outcome.slept || nap || now != self.traffic {
            self.consolidations.push(Consolidation {
                step: self.t,
                world: self.world.unwrap_or(0),
                nap: nap && !outcome.slept,
                replayed: now.0 - self.traffic.0,
                taught: now.1 - self.traffic.1,
            });
        }
        self.traffic = now;
        self.naps = traffic.naps;
    }

    fn first(&mut self, what: Milestone) {
        if !self.here.found.insert(what) {
            return;
        }
        self.firsts.push(First {
            step: self.t,
            world: self.world.unwrap_or(0),
            what,
        });
    }

    fn snap(&mut self, memory: &Memory, sim: &Sim, outcome: &Outcome) {
        if self.bumps == 0 && self.here.bumped {
            self.first(Milestone::NoBumps);
        }
        let world = self.world.unwrap_or(0);
        let snapshot = snapshot(memory, sim, &self.here.viewed, self.t, world);
        if snapshot.coverage >= COVERED && snapshot.accuracy.is_some_and(|a| a >= SETTLED) {
            self.first(Milestone::MapSettled);
        }
        let traffic = memory.traffic();
        self.snapshots.push(Snapshot {
            energy: outcome.energy,
            written: traffic.written,
            naps: traffic.naps,
            replayed: traffic.replayed,
            taught: traffic.taught,
            sleeps: self.sleeps,
            meals: self.meals,
            bumps: self.bumps,
            ..snapshot
        });
        self.bumps = 0;
    }
}

/// The believed and real maps, memory's size, and coverage and accuracy over
/// the squares `viewed` in this world, at step `t`; the counters are left at
/// zero for the recorder to fill.
fn snapshot(
    memory: &Memory,
    sim: &Sim,
    viewed: &HashSet<Pos>,
    step: usize,
    world: usize,
) -> Snapshot {
    let start = sim.start();
    let (mut real, mut believed, mut source, mut sure) =
        (String::new(), String::new(), String::new(), String::new());
    let (mut seen, mut right) = (0i32, 0i32);
    for p in squares(sim) {
        let cell = sim.grid().get(p);
        let (belief, from) = memory.explain(p.shift(-start.x, -start.y));
        let known = from != Source::Unknown;
        let guess = if known { most_likely(&belief) } else { None };
        real.push(glyph(Some(cell)));
        believed.push(glyph(guess));
        source.push(source_letter(from));
        sure.push(sureness(&belief));
        if viewed.contains(&p) {
            seen += 1;
            right += i32::from(guess == Some(cell));
        }
    }
    Snapshot {
        step,
        world,
        real,
        believed,
        source,
        sure,
        x: sim.pos().x,
        y: sim.pos().y,
        energy: 0,
        coverage: share(seen, sim.grid().width() * sim.grid().height()),
        accuracy: (seen > 0).then(|| share(right, seen)),
        diary: memory.diary_len(),
        maps: memory.contexts(),
        active: memory.active(),
        written: 0,
        naps: 0,
        replayed: 0,
        taught: 0,
        sleeps: 0,
        meals: 0,
        bumps: 0,
    }
}

/// `part / whole`, to three decimals (keeps the JSON small).
fn share(part: i32, whole: i32) -> f64 {
    (f64::from(part) / f64::from(whole) * 1000.0).round() / 1000.0
}

/// Grid squares plus a one-square border, row by row.
pub fn squares(sim: &Sim) -> impl Iterator<Item = Pos> {
    let (w, h) = (sim.grid().width(), sim.grid().height());
    (-1..=h).flat_map(move |y| (-1..=w).map(move |x| Pos { x, y }))
}

pub fn glyph(cell: Option<Cell>) -> char {
    match cell {
        None => '?',
        Some(Cell::Empty) => '.',
        Some(Cell::Wall) => '#',
        Some(Cell::Food) => '*',
        Some(Cell::Hazard) => '^',
    }
}

pub fn source_letter(s: Source) -> char {
    match s {
        Source::Pattern => 'p',
        Source::Active => 'a',
        Source::Diary => 'd',
        Source::Map => 'm',
        Source::Unknown => 'u',
    }
}

/// How sure a belief is, from `0` (uniform) to `9` (certain).
pub fn sureness(b: &Belief) -> char {
    let top = b.iter().copied().fold(0.0, f64::max);
    let level = ((top - 0.25) / 0.75 * 9.0).round().clamp(0.0, 9.0) as u32;
    char::from_digit(level, 10).unwrap_or('0')
}

/// The bush test's life on `seed` under `setting`, watched: four upbringing
/// worlds (bush, barren, bush, barren) then a new bush world, as in
/// [`crate::life::life`]. Also returns each world's stay.
pub fn grow(setting: Setting, seed: u64) -> Result<(Growth, Vec<Stay>), SimError> {
    let mut rec = Recorder::default();
    let next = bushes();
    let (mut mind, raised) = raise_watched(setting, seed, &next, |w, m, s, o, p| {
        rec.watch(w, m, s, o, p)
    })?;
    let test_seed = seed + test_offset(&next);
    let test = live_watched(
        &mut mind,
        next.clone(),
        test_seed,
        BUSH_STEPS,
        |m, s, o, p| rec.watch(RAISED, m, s, o, p),
    )?;
    let sim = Sim::new(next, test_seed)?;
    let names = ["bush", "barren", "bush", "barren"];
    let mut worlds: Vec<(usize, &'static str)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (i * crate::life::WORLD_STEPS, *n))
        .collect();
    worlds.push((RAISED * crate::life::WORLD_STEPS, "new bush"));
    let growth = Growth {
        seed,
        width: sim.grid().width() + 2,
        height: sim.grid().height() + 2,
        every: EVERY,
        worlds,
        snapshots: rec.snapshots,
        consolidations: rec.consolidations,
        firsts: rec.firsts,
    };
    let mut stays = raised.to_vec();
    stays.push(test);
    Ok((growth, stays))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{WORLD_STEPS, live, raise};

    const SEED: u64 = 101;

    #[test]
    fn watching_leaves_the_life_unchanged() {
        let setting = Setting::from(crate::memory::Recall::default());
        let (_, watched) = grow(setting, SEED).expect("world");
        let next = bushes();
        let (mut mind, raised) = raise(setting, SEED, &next).expect("world");
        let test = live(
            &mut mind,
            next.clone(),
            SEED + test_offset(&next),
            BUSH_STEPS,
        )
        .expect("world");
        let mut plain = raised.to_vec();
        plain.push(test);
        assert_eq!(format!("{watched:?}"), format!("{plain:?}"));
    }

    #[test]
    fn snapshots_are_regular_and_firsts_come_once_per_world() {
        let setting = Setting::from(crate::memory::Recall::default());
        let (g, stays) = grow(setting, SEED).expect("world");
        let steps = RAISED * WORLD_STEPS + BUSH_STEPS;
        assert_eq!(g.snapshots.len(), steps / EVERY);
        assert!(
            g.snapshots
                .iter()
                .enumerate()
                .all(|(i, s)| s.step == (i + 1) * EVERY)
        );
        let squares = (g.width * g.height) as usize;
        assert!(g.snapshots.iter().all(|s| s.believed.len() == squares));
        let mut seen = HashSet::new();
        assert!(g.firsts.iter().all(|f| seen.insert((f.world, f.what))));
        let meals: u32 = stays.iter().map(|s| s.meals).sum();
        assert_eq!(g.snapshots.last().map(|s| s.meals), Some(meals));
        let sleeps: u32 = stays.iter().map(|s| s.sleeps).sum();
        let slept = g.consolidations.iter().filter(|c| !c.nap).count();
        assert_eq!(slept as u32, sleeps);
    }

    #[test]
    fn a_return_meal_follows_a_first_meal() {
        let setting = Setting::from(crate::memory::Recall::default());
        let (g, _) = grow(setting, SEED).expect("world");
        for back in g
            .firsts
            .iter()
            .filter(|f| f.what == Milestone::ReturnToFood)
        {
            let first = g
                .firsts
                .iter()
                .find(|f| f.world == back.world && f.what == Milestone::FirstMeal);
            assert!(first.is_some_and(|f| f.step < back.step));
        }
    }

    #[test]
    fn sureness_spans_uniform_to_certain() {
        assert_eq!(sureness(&[0.25; 4]), '0');
        assert_eq!(sureness(&[1.0, 0.0, 0.0, 0.0]), '9');
    }
}
