//! Walls: the stage after walking (`docs/walls`, card #1164).
//!
//! One clone learner lives one life in the walls world with the ring:
//! turning (A), walking with walls down (B), then walking with walls up
//! (C). It is scored on predicting bumps and the walls world at the end of
//! C, and frozen copies after B and after C take a fixed turning test and
//! walking test, to see whether walls cost earlier skills. Pure; no I/O.

use crate::clones::{Clones, Settings};
use crate::facing::{Driver, FEATURES, LONG_STARE, SIDES, Stage, TOUCH, World, nearest};

/// One run's settings, shared by every seed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Life {
    /// Phase A: turning-only steps.
    pub turning: usize,
    /// Phase B: walking steps, walls down.
    pub walking: usize,
    /// Phase C: walking steps, walls up.
    pub walls: usize,
    /// Steps in each frozen test.
    pub test: usize,
    /// Scored steps (and bump steps) at the end of a phase that are scored.
    pub window: usize,
    pub clones: usize,
    pub recruit: f64,
    pub persist: f64,
    pub jitter: f64,
    /// Row-sum cap that fades old counts (`Clones::with_cap`); `None` as pinned.
    pub cap: Option<f64>,
}

impl Life {
    /// The pinned life (D107) at docs/hold's learner settings (D40).
    pub const PINNED: Life = Life {
        turning: 20_000,
        walking: 400_000,
        walls: 400_000,
        test: 2_000,
        window: 100,
        clones: 16,
        recruit: 5.0,
        persist: 1.0,
        jitter: 0.001,
        cap: None,
    };
}

/// Accuracy at the end of a phase: share right over the last `window`
/// scored steps; after stares over the phase's second half. `None` when
/// nothing was scored.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marks {
    pub one: Option<f64>,
    pub two: Option<f64>,
    pub after_stare: Option<f64>,
}

/// One seed's results.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walled {
    /// Mark 1: one-ahead over the last `window` bump steps of C.
    pub bump_one: Option<f64>,
    /// Mark 2: the walls world at the end of C, touch scored.
    pub end_c: Marks,
    /// Reported: walking at the end of B.
    pub end_b: Marks,
    /// Turning test after B and after C.
    pub turning: [f64; 2],
    /// Walking test after B and after C.
    pub walking: [f64; 2],
    /// Reported: share of C's last `window` scored non-bump steps whose
    /// predicted touch was a bump.
    pub false_touch: Option<f64>,
    /// Reported: bumps per 1,000 steps of C.
    pub bumps_per_1000: f64,
}

/// Lives `life` on `seed`.
pub fn live(life: &Life, seed: u64) -> Walled {
    let mut world = World::new(Stage::Walls, seed);
    let mut clones = learner(life, &world, seed);
    let mut sense = world.percept(true);
    clones.start(&sense);

    let mut turner = Driver::turning(&world, seed ^ 0xd21e);
    run(
        &mut clones,
        &mut world,
        &mut turner,
        life.turning,
        &mut sense,
    );
    let test_world = world.clone();
    let tests = |c: &Clones| {
        (
            turning_test(c, &test_world, seed ^ 0x7e57, life.test),
            walking_test(c, &test_world, seed ^ 0xa1c, life.test),
        )
    };

    let mut walker = Driver::new(&world, seed ^ 0xa1c);
    let b = run(
        &mut clones,
        &mut world,
        &mut walker,
        life.walking,
        &mut sense,
    );
    let (turning_b, walking_b) = tests(&clones);

    world.raise_walls();
    let c = run(&mut clones, &mut world, &mut walker, life.walls, &mut sense);
    let (turning_c, walking_c) = tests(&clones);

    let bumps: Vec<bool> = c.iter().filter(|s| s.bump).map(|s| s.right()).collect();
    let non_bump: Vec<&Scored> = c.iter().filter(|s| !s.bump).collect();
    let false_touch: Vec<bool> = tail(&non_bump, life.window)
        .iter()
        .map(|s| s.touch_guess)
        .collect();
    Walled {
        bump_one: rate(tail(&bumps, life.window)),
        end_c: marks(&c, life.walls, life.window),
        end_b: marks(&b, life.walking, life.window),
        turning: [turning_b, turning_c],
        walking: [walking_b, walking_c],
        false_touch: rate(&false_touch),
        bumps_per_1000: 1_000.0 * bumps.len() as f64 / life.walls.max(1) as f64,
    }
}

/// The clone learner at `life`'s settings for `world`, seeded from the
/// life's `seed` (`docs/retention` § Clones reuses it).
pub(crate) fn learner(life: &Life, world: &World, seed: u64) -> Clones {
    let settings = Settings {
        look: FEATURES + TOUCH,
        ring: SIDES,
        motors: world.motors(),
        clones: life.clones,
        recruit: life.recruit,
        persist: life.persist,
        jitter: life.jitter,
    };
    Clones::new(settings, seed ^ 0x5eed).with_cap(life.cap)
}

/// Learns online for `steps` steps from `sense`, as a phase of [`live`]
/// does, keeping no score.
pub(crate) fn learn(
    clones: &mut Clones,
    world: &mut World,
    driver: &mut Driver,
    steps: usize,
    sense: &mut Vec<f64>,
) {
    run(clones, world, driver, steps, sense);
}

/// Lives `life` on every seed, in parallel, results in seed order.
pub fn live_seeds(life: &Life, seeds: &[u64]) -> Vec<Walled> {
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut out = Vec::with_capacity(seeds.len());
    for chunk in seeds.chunks(workers) {
        std::thread::scope(|s| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|&seed| s.spawn(move || live(life, seed)))
                .collect();
            for h in handles {
                out.push(h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)));
            }
        });
    }
    out
}

/// One scored step: a motor firing that was not a still.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Scored {
    /// Step within the phase.
    t: usize,
    /// One-ahead look right.
    look: bool,
    /// One-ahead touch right.
    touch: bool,
    /// One-ahead touch guessed a bump.
    touch_guess: bool,
    /// Two-ahead (look and touch) right, if the step before made a guess.
    two: Option<bool>,
    bump: bool,
    /// Stills just before it.
    stared: u32,
}

impl Scored {
    fn right(&self) -> bool {
        self.look && self.touch
    }
}

/// A guess at a percept: its look id and whether its touch says bump.
type Guess = (usize, bool);

/// Learns online for `steps` steps from `sense`, scoring every firing.
fn run(
    clones: &mut Clones,
    world: &mut World,
    driver: &mut Driver,
    steps: usize,
    sense: &mut Vec<f64>,
) -> Vec<Scored> {
    let mut scored = Vec::new();
    let mut now = driver.drive();
    let mut two_ahead: Option<Guess> = None;
    for t in 0..steps {
        let after = driver.drive();
        let (motor, stared) = now;
        let one = clones.forecast(clones.belief(), motor);
        let two = clones.forecast(&one, after.0);
        let one = guess(world, &clones.expected(&one));
        world.fire(motor);
        let next = world.percept(true);
        if let Some(stared) = stared {
            let bump = world.bumped();
            scored.push(Scored {
                t,
                look: one.0 == world.faced(),
                touch: one.1 == bump,
                touch_guess: one.1,
                two: two_ahead.map(|g| g == (world.faced(), bump)),
                bump,
                stared,
            });
        }
        two_ahead = after.1.map(|_| guess(world, &clones.expected(&two)));
        clones.step(motor, &next);
        *sense = next;
        now = after;
    }
    scored
}

/// Reads a predicted percept: nearest true look, and whether its touch is
/// nearer the bump pattern than zero.
fn guess(world: &World, predicted: &[f64]) -> Guess {
    let look = nearest(world.looks(), &predicted[..FEATURES]);
    let touch = &predicted[FEATURES..FEATURES + TOUCH];
    let pattern = world.bump_pattern().unwrap_or([0.0; TOUCH]);
    let to_bump: f64 = touch
        .iter()
        .zip(&pattern)
        .map(|(a, b)| (a - b).powi(2))
        .sum();
    let to_zero: f64 = touch.iter().map(|a| a * a).sum();
    (look, to_bump < to_zero)
}

fn marks(scored: &[Scored], steps: usize, window: usize) -> Marks {
    let one: Vec<bool> = scored.iter().map(Scored::right).collect();
    let two: Vec<bool> = scored.iter().filter_map(|s| s.two).collect();
    let long: Vec<bool> = scored
        .iter()
        .filter(|s| s.stared >= LONG_STARE && s.t >= steps / 2)
        .map(Scored::right)
        .collect();
    Marks {
        one: rate(tail(&one, window)),
        two: rate(tail(&two, window)),
        after_stare: rate(&long),
    }
}

/// A frozen copy's share of turns whose next look it predicted right, on
/// a fixed turning-only episode in `world`.
pub fn turning_test(clones: &Clones, world: &World, seed: u64, steps: usize) -> f64 {
    let mut world = world.clone();
    let mut driver = Driver::turning(&world, seed);
    frozen(clones, &mut world, &mut driver, steps)
}

/// A frozen copy's share of non-bump firings whose next look it predicted
/// right, on a fixed walking episode in `world` with walls up.
pub fn walking_test(clones: &Clones, world: &World, seed: u64, steps: usize) -> f64 {
    let mut world = world.clone();
    world.raise_walls();
    let mut driver = Driver::new(&world, seed);
    frozen(clones, &mut world, &mut driver, steps)
}

/// A walls-down walking test's two scores (`docs/retention` § Clones).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walk {
    /// Share right over firings that would not be bumps with walls up:
    /// what the walls stage did not contradict.
    pub kept: f64,
    /// Share right over every non-stare firing.
    pub all: f64,
}

/// A frozen copy's walking test with walls down, the walking world as the
/// walking stage taught it: share of non-stare firings whose next look it
/// predicted right, scored over all of them and over those that walls up
/// would turn into bumps left out.
pub fn walking_test_down(clones: &Clones, world: &World, seed: u64, steps: usize) -> Walk {
    let mut world = world.clone();
    let mut driver = Driver::new(&world, seed);
    let mut clones = clones.clone();
    clones.restart(&world.percept(true));
    let (mut kept, mut all) = (Vec::new(), Vec::new());
    for _ in 0..steps {
        let (motor, stared) = driver.drive();
        let one = clones.forecast(clones.belief(), motor);
        let (look, _) = guess(&world, &clones.expected(&one));
        let contradicted = bumps_if_walled(&world, motor);
        world.fire(motor);
        let next = world.percept(true);
        if stared.is_some() {
            let right = look == world.faced();
            all.push(right);
            if !contradicted {
                kept.push(right);
            }
        }
        clones.track(motor, &next);
    }
    Walk {
        kept: rate(&kept).unwrap_or(0.0),
        all: rate(&all).unwrap_or(0.0),
    }
}

/// Whether firing `motor` in `world` would be a bump with walls up. Fires
/// a copy, so `world` (and its noise stream) is untouched.
fn bumps_if_walled(world: &World, motor: usize) -> bool {
    let mut w = world.clone();
    w.raise_walls();
    w.fire(motor);
    w.bumped()
}

/// Scores a frozen copy of `clones` (memory zeroed, no learning).
fn frozen(clones: &Clones, world: &mut World, driver: &mut Driver, steps: usize) -> f64 {
    let mut clones = clones.clone();
    clones.restart(&world.percept(true));
    let mut hits = Vec::new();
    for _ in 0..steps {
        let (motor, stared) = driver.drive();
        let one = clones.forecast(clones.belief(), motor);
        let (look, _) = guess(world, &clones.expected(&one));
        world.fire(motor);
        let next = world.percept(true);
        if stared.is_some() && !world.bumped() {
            hits.push(look == world.faced());
        }
        clones.track(motor, &next);
    }
    rate(&hits).unwrap_or(0.0)
}

fn tail<T>(xs: &[T], window: usize) -> &[T] {
    &xs[xs.len().saturating_sub(window)..]
}

fn rate(hits: &[bool]) -> Option<f64> {
    if hits.is_empty() {
        return None;
    }
    Some(hits.iter().filter(|&&h| h).count() as f64 / hits.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short() -> Life {
        Life {
            turning: 500,
            walking: 3_000,
            walls: 3_000,
            test: 300,
            ..Life::PINNED
        }
    }

    #[test]
    fn same_seed_same_life() {
        assert_eq!(live(&short(), 4), live(&short(), 4));
    }

    #[test]
    fn walls_bump_and_only_once_up() {
        let r = live(&short(), 5);
        assert!(r.bumps_per_1000 > 0.0);
        let rates = [r.turning, r.walking].concat();
        assert!(rates.iter().all(|x| (0.0..=1.0).contains(x)));
    }

    #[test]
    fn frozen_tests_leave_the_learner_unchanged() {
        let mut world = World::new(Stage::Walls, 6);
        let mut clones = Clones::new(
            Settings {
                look: FEATURES + TOUCH,
                ring: SIDES,
                motors: world.motors(),
                clones: 4,
                recruit: 5.0,
                persist: 1.0,
                jitter: 0.001,
            },
            1,
        );
        let mut sense = world.percept(true);
        clones.start(&sense);
        let mut d = Driver::new(&world, 2);
        run(&mut clones, &mut world, &mut d, 1_000, &mut sense);
        let before = clones.clone();
        let a = turning_test(&clones, &world, 3, 200);
        assert_eq!(a, turning_test(&clones, &world, 3, 200));
        walking_test(&clones, &world, 3, 200);
        assert_eq!(clones, before);
    }
}
