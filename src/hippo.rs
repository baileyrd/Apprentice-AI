//! Hippocampus occupant: the clone learner over the 3x3 view (card #1185,
//! D176, docs/hippo). Step 1 only watches: it learns the next view from
//! the view and the motor, forecasts it, and scores its forecast beside the
//! believed map's on the same steps. Nothing it learns reaches behaviour.
//!
//! Pure; no I/O. The learner is `clones` unchanged (D40 settings).

use crate::body::{Action, Observation};
use crate::clones::{Clones, Settings};
use crate::model::{BY_KIND, Belief, KINDS};
use crate::world::{Cell, Dir, Pos};

/// Cells in a view.
const CELLS: usize = 9;
/// Move ×4, eat, rest (a cry counts as a rest: it moves nothing).
const MOTORS: usize = 6;

/// D40's learner settings, the ones #633 was judged with.
pub const SETTINGS: Settings = Settings {
    look: CELLS * KINDS,
    ring: 0,
    motors: MOTORS,
    clones: 16,
    recruit: 5.0,
    persist: 1.0,
    jitter: 0.001,
};

/// Forecast errors so far, in cells (of nine per step).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Steps scored.
    pub steps: u64,
    /// Wrong cells, clones' forecast and the believed map's.
    pub clones: u64,
    pub map: u64,
    /// Cells the map had never sighted (it guesses `Empty`), and how many
    /// of them each forecast got wrong.
    pub unseen: u64,
    pub unseen_clones: u64,
    pub unseen_map: u64,
}

impl Tally {
    /// What was added since `earlier`.
    pub fn since(self, earlier: Tally) -> Tally {
        Tally {
            steps: self.steps - earlier.steps,
            clones: self.clones - earlier.clones,
            map: self.map - earlier.map,
            unseen: self.unseen - earlier.unseen,
            unseen_clones: self.unseen_clones - earlier.unseen_clones,
            unseen_map: self.unseen_map - earlier.unseen_map,
        }
    }
}

/// The view forecast for the step to come.
#[derive(Debug, Clone, PartialEq)]
struct Forecast {
    /// The top view's cells (scored, step 1).
    cells: [Cell; CELLS],
    /// Every view's prototype weighted by belief, per square (step 2).
    dist: [Belief; CELLS],
    /// The top view's share of the belief.
    confidence: f64,
}

/// A forecast handed to the map before it senses (step 2).
pub type Hint = ([Belief; CELLS], f64);

/// The clone learner, watching.
#[derive(Debug, Clone, PartialEq)]
pub struct Hippo {
    clones: Clones,
    /// Motor fired last, and the view it forecast for now.
    forecast: Option<Forecast>,
    last_motor: Option<usize>,
    /// A jump (sleep, respawn) since the last view: no transition to learn.
    jumped: bool,
    tally: Tally,
}

fn motor(action: Action) -> usize {
    match action {
        Action::Move(d) => Dir::ALL.iter().position(|&x| x == d).unwrap_or(0),
        Action::Eat => 4,
        Action::Rest | Action::Cry(_) => 5,
    }
}

fn percept(view: &[Cell; CELLS]) -> Vec<f64> {
    let mut out = vec![0.0; CELLS * KINDS];
    for (i, &c) in view.iter().enumerate() {
        let k = BY_KIND.iter().position(|&b| b == c).unwrap_or(0);
        out[i * KINDS + k] = 1.0;
    }
    out
}

/// The cells a look prototype stands for: its largest number in each group.
fn cells(look: &[f64]) -> [Cell; CELLS] {
    let mut out = [Cell::Empty; CELLS];
    for (i, cell) in out.iter_mut().enumerate() {
        let group = &look[i * KINDS..(i + 1) * KINDS];
        let best = (0..KINDS).max_by(|&a, &b| group[a].total_cmp(&group[b]));
        *cell = BY_KIND[best.unwrap_or(0)];
    }
    out
}

/// Each square's kinds from a mixed look, normalised, never below 1e-6.
fn dists(look: &[f64]) -> [Belief; CELLS] {
    std::array::from_fn(|i| {
        let group = &look[i * KINDS..(i + 1) * KINDS];
        let raw: [f64; KINDS] = std::array::from_fn(|k| group[k].max(1e-6));
        let sum: f64 = raw.iter().sum();
        raw.map(|x| x / sum)
    })
}

impl Hippo {
    /// With D40's settings.
    pub fn new(seed: u64) -> Self {
        Self::with(SETTINGS, seed)
    }

    /// With other settings (a disclosed tuning row, never a default).
    pub fn with(settings: Settings, seed: u64) -> Self {
        Self {
            clones: Clones::new(settings, seed ^ 0x1155),
            forecast: None,
            last_motor: None,
            jumped: false,
            tally: Tally::default(),
        }
    }

    /// Errors so far.
    pub fn tally(&self) -> Tally {
        self.tally
    }

    /// Hidden clones so far.
    pub fn size(&self) -> usize {
        self.clones.size()
    }

    /// The body jumped (slept and woke elsewhere): the next view follows
    /// no motor.
    pub fn jump(&mut self) {
        self.jumped = true;
        self.forecast = None;
    }

    /// Sees `obs`: scores last step's forecast against it, beside
    /// `believes` (the map's belief at a square, read before the map
    /// learns this view), then learns the transition.
    /// Returns the forecast it made of this view, for the map to use as a
    /// prior (step 2); `None` after a jump or at the start.
    pub fn see(
        &mut self,
        obs: &Observation,
        believes: impl Fn(Pos) -> Option<Cell>,
    ) -> Option<Hint> {
        let made = self.forecast.take();
        if let Some(f) = &made {
            self.score(obs, &f.cells, &believes);
        }
        let x = percept(&obs.view);
        match (self.clones.started(), self.jumped) {
            (true, false) => {
                self.clones.step(self.last_motor.unwrap_or(5), &x);
            }
            (true, true) => self.clones.cut(&x),
            (false, _) => self.clones.start(&x),
        }
        self.jumped = false;
        made.map(|f| (f.dist, f.confidence))
    }

    fn score(
        &mut self,
        obs: &Observation,
        forecast: &[Cell; CELLS],
        believes: &impl Fn(Pos) -> Option<Cell>,
    ) {
        let t = &mut self.tally;
        t.steps += 1;
        for (i, &sensed) in obs.view.iter().enumerate() {
            let (dx, dy) = Observation::view_delta(i);
            let guess = believes(obs.offset.shift(dx, dy));
            let map_wrong = guess.unwrap_or(Cell::Empty) != sensed;
            let clones_wrong = forecast[i] != sensed;
            t.clones += u64::from(clones_wrong);
            t.map += u64::from(map_wrong);
            if guess.is_none() {
                t.unseen += 1;
                t.unseen_clones += u64::from(clones_wrong);
                t.unseen_map += u64::from(map_wrong);
            }
        }
    }

    /// The action chosen for the view just seen: forecasts the next view.
    pub fn plan(&mut self, action: Action) {
        let m = motor(action);
        self.last_motor = Some(m);
        if self.clones.belief().is_empty() {
            return;
        }
        let ahead = self.clones.forecast(self.clones.belief(), m);
        let mix = self.clones.mix(&ahead);
        self.forecast = Some(Forecast {
            cells: cells(&self.clones.expected(&ahead)),
            dist: dists(&mix),
            confidence: self.clones.top_share(&ahead),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(view: [Cell; CELLS]) -> Observation {
        Observation {
            view,
            energy: 10,
            offset: Pos { x: 0, y: 0 },
        }
    }

    const E: Cell = Cell::Empty;
    const W: Cell = Cell::Wall;

    #[test]
    fn percept_is_one_hot_per_cell() {
        let x = percept(&[E, W, E, E, E, E, E, E, E]);
        assert_eq!(x.len(), CELLS * KINDS);
        assert_eq!(x.iter().sum::<f64>(), CELLS as f64);
        assert_eq!(cells(&x), [E, W, E, E, E, E, E, E, E]);
    }

    #[test]
    fn learns_a_two_view_cycle_and_forecasts_it() {
        let (a, b) = ([E; CELLS], [W; CELLS]);
        let mut h = Hippo::new(1);
        let east = Action::Move(Dir::East);
        for i in 0..300 {
            h.see(&obs(if i % 2 == 0 { a } else { b }), |_| None);
            h.plan(east);
        }
        let t = h.tally();
        assert_eq!(t.steps, 299);
        let late = h.tally();
        for i in 300..400 {
            h.see(&obs(if i % 2 == 0 { a } else { b }), |_| Some(E));
            h.plan(east);
        }
        let d = h.tally().since(late);
        assert_eq!(d.steps, 100);
        assert!(d.clones <= 9, "a cycle is learned: {d:?}");
        assert_eq!(
            d.map, 450,
            "the map guessing empty is wrong on every wall cell: {d:?}"
        );
    }

    #[test]
    fn a_jump_scores_nothing_and_learns_no_transition() {
        let mut h = Hippo::new(2);
        h.see(&obs([E; CELLS]), |_| None);
        h.plan(Action::Eat);
        h.jump();
        h.see(&obs([W; CELLS]), |_| None);
        assert_eq!(h.tally().steps, 0);
    }

    #[test]
    fn a_jump_drops_pending_credit() {
        let (a, b, c) = ([E; CELLS], [W; CELLS], [Cell::Food; CELLS]);
        let mut h = Hippo::new(4);
        let east = Action::Move(Dir::East);
        h.see(&obs(a), |_| None);
        h.plan(east);
        h.see(&obs(b), |_| None); // a view change: credit pending
        h.plan(east);
        h.jump();
        h.see(&obs(a), |_| None);
        h.plan(Action::Move(Dir::West));
        let (n, motors) = (h.clones.size(), [0, 1, 2, 3]);
        let before = h.clones.mass(n, &motors);
        h.see(&obs(c), |_| None); // the next change must not credit the old tag
        assert_eq!(h.clones.mass(n, &motors), before);
    }

    #[test]
    fn unsighted_cells_are_counted_apart() {
        let mut h = Hippo::new(3);
        h.see(&obs([E; CELLS]), |_| None);
        h.plan(Action::Rest);
        h.see(&obs([W; CELLS]), |_| None);
        let t = h.tally();
        assert_eq!((t.unseen, t.unseen_map), (9, 9));
    }
}
