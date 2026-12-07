//! The seasons world's measures (docs/seasons, card #1708, D133–D138):
//! how soon after each season's turn the agent eats in the new band
//! (anticipation latency), and whether it stood ready, in the new band or a
//! row from it, as the season turned. Read from the world and the agent's
//! steps alone, so any agent can be measured; and wired into the transfer
//! harness ([`crate::carry`]) per arm.

use std::fmt;
use std::thread;

use crate::carry::{self, Plan, Row};
use crate::episode::{Step, Watch};
use crate::life::{self, Setting};
use crate::sim::{Config, Event, Seasons, Sim, SimError};

/// Turns that begin in the first this many steps feed the marked readings.
pub const FIRST: u64 = 1_000;

/// One season's turn as the agent met it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    /// The step the season turned at.
    pub at: u64,
    /// Steps to the first meal in the new band; the season's length if
    /// none came before the next turn or the end of the world.
    pub latency: u64,
    /// It stood in the new band, or a row from it, as the season turned.
    pub ready: bool,
    /// Share of the grid's rows that count as ready: the chance level.
    pub chance: f64,
}

/// Watches turns in a seasons world; in any other world it sees none.
#[derive(Debug, Default, Clone)]
pub struct Tracker {
    turns: Vec<Turn>,
    /// The open turn, waiting for its first meal.
    open: Option<Turn>,
    /// The last step seen.
    last: u64,
}

impl Tracker {
    /// The turns seen. An open turn counts with its latency at the length,
    /// unless it fell on the last step seen: then it was never lived.
    pub fn turns(&self) -> Vec<Turn> {
        let mut all = self.turns.clone();
        all.extend(self.open.filter(|t| t.at < self.last));
        all
    }

    fn turn(&mut self, seasons: Seasons, sim: &Sim) {
        self.turns.extend(self.open.take());
        let height = sim.grid().height();
        let (from, to) = seasons.rows(seasons.band(sim.t()), height);
        let (lo, hi) = ((from - 1).max(0), (to + 1).min(height));
        self.open = Some(Turn {
            at: sim.t(),
            latency: seasons.length.get(),
            ready: (lo..hi).contains(&sim.pos().y),
            chance: f64::from(hi - lo) / f64::from(height),
        });
    }
}

impl<P: ?Sized> Watch<P> for Tracker {
    fn after(&mut self, _agent: &P, sim: &Sim, step: &Step) {
        let Some(seasons) = sim.config().seasons else {
            return;
        };
        self.last = sim.t();
        // A meal on the turning step was in the old band.
        if step.outcome.event == Event::Ate
            && let Some(open) = self.open.as_mut()
        {
            open.latency = open.latency.min(sim.t() - open.at);
            self.turns.extend(self.open.take());
        }
        if seasons.turns_at(sim.t()) {
            self.turn(seasons, sim);
        }
    }
}

/// What the turns showed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Anticipation {
    /// Turns that began in the first [`FIRST`] steps.
    pub turns_first_1k: u32,
    /// Mean latency over those turns (the marked reading).
    pub latency_first_1k: f64,
    pub ready_first_1k: f64,
    pub turns: u32,
    pub latency: f64,
    pub ready: f64,
    /// Mean chance level of `ready`.
    pub chance: f64,
}

fn mean(xs: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = xs.fold((0.0, 0_u32), |(s, n), x| (s + x, n + 1));
    if n == 0 { 0.0 } else { sum / f64::from(n) }
}

impl Anticipation {
    pub fn of(turns: &[Turn]) -> Self {
        let early: Vec<&Turn> = turns.iter().filter(|t| t.at < FIRST).collect();
        let latency = |ts: &[&Turn]| mean(ts.iter().map(|t| t.latency as f64));
        let ready = |ts: &[&Turn]| mean(ts.iter().map(|t| f64::from(u8::from(t.ready))));
        let all: Vec<&Turn> = turns.iter().collect();
        Self {
            turns_first_1k: early.len() as u32,
            latency_first_1k: latency(&early),
            ready_first_1k: ready(&early),
            turns: all.len() as u32,
            latency: latency(&all),
            ready: ready(&all),
            chance: mean(all.iter().map(|t| t.chance)),
        }
    }
}

/// The seasons plan (D136): four seasons worlds of 1,000 steps, then an
/// unseen seasons world of 6,000 steps on seed + 6,000. `world` is
/// [`life::seasons`] or a tuning variant of it.
pub fn plan(world: Config) -> Result<Plan, carry::PlanError> {
    let offset = life::test_offset(&world);
    Plan::new(
        world.clone(),
        life::UPBRINGING,
        life::WORLD_STEPS,
        world,
        6_000,
        offset,
    )
}

/// One seed under every arm, with each arm's anticipation in arm order.
#[derive(Debug, Clone)]
pub struct SeasonRow {
    pub row: Row,
    pub arms: Vec<Anticipation>,
}

/// Lives `seed` under every arm of `plan`.
pub fn row(plan: &Plan, setting: Setting, seed: u64) -> Result<SeasonRow, SimError> {
    let (row, trackers) = carry::row_watched(plan, setting, seed, Tracker::default)?;
    let arms = trackers
        .iter()
        .map(|t| Anticipation::of(&t.turns()))
        .collect();
    Ok(SeasonRow { row, arms })
}

/// Why [`rows`] failed.
#[derive(Debug)]
pub enum RowsError {
    Sim(u64, SimError),
    Panicked,
}

impl fmt::Display for RowsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sim(seed, e) => write!(f, "seed {seed}: {e}"),
            Self::Panicked => write!(f, "a worker panicked"),
        }
    }
}

impl std::error::Error for RowsError {}

/// [`row`] for every seed, spread over the machine's cores, in seed order.
pub fn rows(plan: &Plan, setting: Setting, seeds: &[u64]) -> Result<Vec<SeasonRow>, RowsError> {
    let workers = thread::available_parallelism().map_or(1, |n| n.get());
    let chunk = seeds.len().div_ceil(workers).max(1);
    let one = |seed: u64| row(plan, setting, seed).map_err(|e| RowsError::Sim(seed, e));
    let parts: Vec<Result<Vec<SeasonRow>, RowsError>> = thread::scope(|scope| {
        let handles: Vec<_> = seeds
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(|&s| one(s)).collect()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or(Err(RowsError::Panicked)))
            .collect()
    });
    let mut all = Vec::with_capacity(seeds.len());
    for part in parts {
        all.extend(part?);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::RandomAgent;
    use crate::body::Action;
    use crate::episode::run_agent;
    use crate::memory::Recall;
    use crate::sim::Outcome;
    use crate::world::Pos;

    fn step(event: Event) -> Step {
        let sim = Sim::new(life::seasons(), 1).expect("room");
        Step {
            pos: Pos { x: 0, y: 0 },
            obs: sim.observe(),
            action: Action::Rest,
            outcome: Outcome {
                event,
                energy: 50,
                slept: false,
            },
        }
    }

    /// Rests a seasons world to step `t`, showing each step to `tracker`.
    fn rest_to(sim: &mut Sim, tracker: &mut Tracker, t: u64, event_at: &[u64]) {
        while sim.t() < t {
            sim.step(Action::Rest);
            let event = if event_at.contains(&sim.t()) {
                Event::Ate
            } else {
                Event::Rested
            };
            Watch::<()>::after(tracker, &(), sim, &step(event));
        }
    }

    #[test]
    fn latency_runs_from_the_turn_to_the_first_meal_after_it() {
        let mut sim = Sim::new(life::seasons(), 3).expect("room");
        let mut tracker = Tracker::default();
        // Meals at 100 (before any turn), 250 (on the turn: old band), 290.
        rest_to(&mut sim, &mut tracker, 600, &[100, 250, 290]);
        let turns = tracker.turns();
        assert_eq!(turns.iter().map(|t| t.at).collect::<Vec<_>>(), [250, 500]);
        assert_eq!(turns[0].latency, 40);
        assert_eq!(turns[1].latency, 250, "no meal: capped at the length");
    }

    #[test]
    fn ready_counts_the_new_band_and_a_row_either_side() {
        let mut sim = Sim::new(life::seasons(), 3).expect("room");
        let y = sim.pos().y;
        let mut tracker = Tracker::default();
        rest_to(&mut sim, &mut tracker, 751, &[]);
        // Bands of 4 rows: band 1 is rows 4–7, band 2 rows 8–11.
        let turns = tracker.turns();
        assert_eq!(turns[0].ready, (3..9).contains(&y));
        assert_eq!(turns[1].ready, (7..12).contains(&y));
        assert_eq!(turns[2].ready, (0..5).contains(&y));
        assert_eq!([turns[0].chance, turns[2].chance], [0.5, 5.0 / 12.0]);
    }

    #[test]
    fn a_world_without_seasons_has_no_turns() {
        let mut sim = Sim::new(life::bushes(), 3).expect("room");
        let mut tracker = Tracker::default();
        rest_to(&mut sim, &mut tracker, 600, &[300]);
        assert!(tracker.turns().is_empty());
        assert_eq!(Anticipation::of(&[]), Anticipation::default());
    }

    #[test]
    fn the_marked_readings_take_turns_from_the_first_thousand_steps() {
        let turn = |at, latency, ready| Turn {
            at,
            latency,
            ready,
            chance: 0.5,
        };
        let a = Anticipation::of(&[
            turn(250, 10, true),
            turn(500, 30, false),
            turn(750, 50, false),
            turn(1_000, 250, true),
        ]);
        assert_eq!((a.turns_first_1k, a.latency_first_1k), (3, 30.0));
        assert_eq!((a.turns, a.latency, a.ready), (4, 85.0, 0.5));
        assert!((a.ready_first_1k - 1.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn any_agent_meets_every_turn() {
        let mut sim = Sim::new(life::seasons(), 5).expect("room");
        let mut tracker = Tracker::default();
        run_agent(
            &mut sim,
            &mut RandomAgent::new(5),
            &mut [],
            2_000,
            &mut tracker,
        );
        let turns = tracker.turns();
        assert_eq!(turns.len(), 7);
        assert!(turns.iter().all(|t| t.latency <= 250));
    }

    #[test]
    fn the_plan_fits_the_harness_and_its_rows_replay() {
        let plan = plan(life::seasons()).expect("fits");
        assert_eq!(plan.unseen_steps(), 6_000);
        let short =
            Plan::new(life::seasons(), 1, 300, life::seasons(), 2_000, 6_000).expect("fits");
        let setting = Setting::from(Recall::default());
        let a = row(&short, setting, 101).expect("room");
        let b = row(&short, setting, 101).expect("room");
        assert_eq!(a.arms, b.arms);
        assert_eq!(a.arms.len(), carry::ARMS.len());
        assert!(a.arms.iter().all(|x| x.turns == 7 && x.turns_first_1k == 3));
    }
}
