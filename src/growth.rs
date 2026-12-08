//! Growth: the apprentice's mind over a life, as snapshots for the mind
//! development timeline (card #446, D96), lived under any dials and dial
//! changes (card #445, D98).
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
use std::fmt;

use serde::Serialize;

use crate::apprentice::Mind;
use crate::body::{Observation, VIEW};
use crate::dials::{BadValue, Change, Dials, Turned};
use crate::life::{
    BUSH_STEPS, Learner, RAISED, Setting, Stay, WORLD_STEPS, bushes, live_tuned, test_offset,
    upbringing,
};
use crate::memory::{Memory, Source};
use crate::model::{Belief, most_likely};
use crate::sim::{Event, Outcome, Regrowth, Sim, SimError};
use crate::world::{Cell, Layout, Pos};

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
    /// Means over the steps since the last snapshot: energy, and surprise at
    /// each view (the model's error, 0 to 2).
    pub mean_energy: f64,
    pub surprise: f64,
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
    /// Dials at birth, and each change made, in step order.
    pub dials: Dials,
    pub changes: Vec<Turned>,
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
    /// Sums since the last snapshot.
    energy: u64,
    surprise: f64,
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
        self.energy += u64::from(outcome.energy);
        self.surprise += mind.surprise();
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
            mean_energy: round(self.energy as f64 / EVERY as f64, 10.0),
            surprise: round(self.surprise / EVERY as f64, 10_000.0),
            ..snapshot
        });
        self.bumps = 0;
        self.energy = 0;
        self.surprise = 0.0;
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
        mean_energy: 0.0,
        surprise: 0.0,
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
    round(f64::from(part) / f64::from(whole), 1000.0)
}

/// `x` rounded to steps of `1 / per`.
fn round(x: f64, per: f64) -> f64 {
    (x * per).round() / per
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

/// One run: what it is lived with at birth, and the dials turned mid-life.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Everything the dials leave alone (the mushroom, other drives).
    pub base: Setting,
    pub dials: Dials,
    /// Changes in any order; applied in step order, before that step.
    pub changes: Vec<Change>,
}

impl Plan {
    /// Today's defaults with nothing turned.
    pub fn plain(base: Setting) -> Self {
        Self {
            base,
            dials: Dials::default(),
            changes: Vec::new(),
        }
    }
}

/// Why a run could not be lived.
#[derive(Debug)]
pub enum GrowError {
    Sim(SimError),
    Dial(BadValue),
    /// A change after the life ends, at this step.
    Late(usize),
}

impl From<SimError> for GrowError {
    fn from(e: SimError) -> Self {
        Self::Sim(e)
    }
}

impl From<BadValue> for GrowError {
    fn from(e: BadValue) -> Self {
        Self::Dial(e)
    }
}

impl fmt::Display for GrowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sim(e) => write!(f, "{e}"),
            Self::Dial(e) => write!(f, "{e}"),
            Self::Late(step) => write!(f, "a change at step {step} comes after the life ends"),
        }
    }
}

impl std::error::Error for GrowError {}

/// Steps in the whole life.
pub const LIFE_STEPS: usize = RAISED * WORLD_STEPS + BUSH_STEPS;

/// The bush test's life on `seed` under `plan`, watched: four upbringing
/// worlds (bush, barren, bush, barren) then a new bush world, as in
/// [`crate::life::life`]. Also returns each world's stay. With
/// [`Plan::plain`] it is that life exactly.
pub fn grow(plan: &Plan, seed: u64) -> Result<(Growth, Vec<Stay>), GrowError> {
    let mut changes = plan.changes.clone();
    changes.sort_by_key(|c| c.step);
    let mut dials = plan.dials.check()?;
    // Every change is checked before the life starts, so a turn never fails.
    changes
        .iter()
        .try_fold(dials, |d, c| d.with(c.dial, c.value))?;
    if let Some(late) = changes.iter().find(|c| c.step >= LIFE_STEPS) {
        return Err(GrowError::Late(late.step));
    }
    let next = bushes();
    let mut worlds = upbringing(seed, &next).to_vec();
    worlds.push((next.clone(), seed + test_offset(&next)));
    let mut mind = dials.setting(plan.base).mind(seed);
    let (mut rec, mut turned, mut stays, mut marks) =
        (Recorder::default(), Vec::new(), Vec::new(), Vec::new());
    let mut begun = 0;
    for (w, (config, world_seed)) in worlds.into_iter().enumerate() {
        let steps = if w < RAISED { WORLD_STEPS } else { BUSH_STEPS };
        let here: Vec<Change> = changes
            .iter()
            .filter(|c| (begun..begun + steps).contains(&c.step))
            .copied()
            .collect();
        // A change at a world's first step is made before the world is
        // built, so its layout takes effect in that world.
        for &c in here.iter().filter(|c| c.step == begun) {
            turned.push(dials.turn(c, &mut mind, None)?);
        }
        let mut stops: Vec<usize> = here
            .iter()
            .filter(|c| c.step > begun)
            .map(|c| c.step - begun)
            .collect();
        stops.dedup();
        let name = match config.regrowth {
            Regrowth::Anywhere => "barren",
            Regrowth::InPlace { .. } if w == RAISED => "new bush",
            Regrowth::InPlace { .. } => "bush",
        };
        marks.push((begun, name));
        let world = dials.world(config);
        let mut failed = None;
        let tune = |stop: usize, m: &mut Learner, sim: &mut Sim| {
            for &c in here.iter().filter(|c| c.step - begun == stop) {
                match dials.turn(c, m, Some(&mut *sim)) {
                    Ok(t) => turned.push(t),
                    Err(e) => failed = Some(e),
                }
            }
        };
        let watch = |m: &Learner, s: &Sim, o: &Outcome, p: Pos| rec.watch(w, m, s, o, p);
        stays.push(live_tuned(
            &mut mind, world, world_seed, steps, &stops, tune, watch,
        )?);
        if let Some(e) = failed {
            return Err(e.into());
        }
        begun += steps;
    }
    let grid = Layout::default();
    let growth = Growth {
        seed,
        width: grid.width + 2,
        height: grid.height + 2,
        every: EVERY,
        worlds: marks,
        dials: plan.dials,
        changes: turned,
        snapshots: rec.snapshots,
        consolidations: rec.consolidations,
        firsts: rec.firsts,
    };
    Ok((growth, stays))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dials::Dial;
    use crate::life::{WORLD_STEPS, live, raise};

    const SEED: u64 = 101;

    #[test]
    fn watching_leaves_the_life_unchanged() {
        let setting = Setting::from(crate::memory::Recall::default());
        let (_, watched) = grow(&Plan::plain(setting), SEED).expect("world");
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
        let setting = Setting::from(crate::memory::Recall {
            replay_budget: None,
            ..crate::memory::Recall::default()
        });
        let (g, stays) = grow(&Plan::plain(setting), SEED).expect("world");
        assert_eq!(g.snapshots.len(), LIFE_STEPS / EVERY);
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
        let (g, _) = grow(&Plan::plain(setting), SEED).expect("world");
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

    fn turned(step: usize, dial: Dial, value: f64) -> Plan {
        Plan {
            changes: vec![Change { step, dial, value }],
            ..Plan::plain(Setting::from(crate::memory::Recall::default()))
        }
    }

    #[test]
    fn stopping_to_turn_a_dial_to_its_own_value_changes_nothing() {
        let plain = Plan::plain(Setting::from(crate::memory::Recall::default()));
        let (_, base) = grow(&plain, SEED).expect("world");
        let (g, same) = grow(&turned(2_500, Dial::HazardCost, 10.0), SEED).expect("world");
        assert_eq!(format!("{base:?}"), format!("{same:?}"));
        assert_eq!(g.changes.len(), 1);
    }

    #[test]
    fn a_turned_dial_is_logged_and_changes_the_life() {
        let plain = Plan::plain(Setting::from(crate::memory::Recall::default()));
        let (_, base) = grow(&plain, SEED).expect("world");
        let (g, harsh) = grow(&turned(4_500, Dial::FoodValue, 5.0), SEED).expect("world");
        let turn = g.changes.first().copied();
        assert_eq!(
            turn.map(|t| (t.step, t.from, t.to)),
            Some((4_500, 25.0, 5.0))
        );
        assert_eq!(
            format!("{:?}", &base[..RAISED]),
            format!("{:?}", &harsh[..RAISED])
        );
        assert!(harsh[RAISED].meals > 0 && harsh[RAISED].sleeps > base[RAISED].sleeps);
    }

    #[test]
    fn bad_or_late_changes_are_refused_before_the_life() {
        let bad = grow(&turned(10, Dial::Decay, 2.0), SEED);
        assert!(matches!(bad, Err(GrowError::Dial(_))));
        let late = grow(&turned(LIFE_STEPS, Dial::Decay, 0.1), SEED);
        assert!(matches!(late, Err(GrowError::Late(LIFE_STEPS))));
    }

    #[test]
    fn a_layout_change_at_a_world_boundary_shapes_that_world() {
        let start = RAISED * WORLD_STEPS;
        let (g, _) = grow(&turned(start, Dial::FoodCount, 1.0), SEED).expect("world");
        let first = g
            .snapshots
            .iter()
            .find(|s| s.world == RAISED)
            .expect("snapshot");
        let food = first.real.chars().filter(|&c| c == '*').count();
        assert!(food <= 1, "{food} food squares");
        assert_eq!(g.changes.first().map(|t| t.step), Some(start));
    }
}
