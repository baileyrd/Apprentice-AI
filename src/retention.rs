//! Retention: does learning to walk erase turning?
//!
//! One facing learner lives in the walking world with the heading ring.
//! It first only turns in the centre (phase A), then either walks
//! (phase B) or keeps turning (control C). A frozen turning test, the same
//! episode every time, scores it after A, B and C, and the weight distance
//! each phase moved is measured. Marks are in `docs/retention/README.md`.

use crate::clones::Clones;
use crate::facing::{Driver, FEATURES, Learner, Memory, SIDES, Stage, World, nearest};
use crate::network::NetError;
use crate::walls::{self, Life, Walk};

/// One run's settings, shared by every seed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Retention {
    /// Turning-only steps before walking.
    pub turning: usize,
    /// Walking steps (phase B), and more turning in the control (C).
    pub walking: usize,
    /// Steps in the frozen turning test.
    pub test: usize,
    pub rate: f64,
    /// Per-weight stiffness strength λ for the walking phase, gathered
    /// during turning (`docs/stiffness`). `None` is the plain learner.
    pub stiffness: Option<f64>,
}

/// One seed's results. Test scores are shares of turns predicted right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kept {
    /// Turning test after phase A.
    pub before: f64,
    /// Share of the after-walking test's misses that guessed a view the
    /// centre never shows (a side box's back wall or the dark): the
    /// learner acting as if it stood somewhere else.
    pub misplaced: f64,
    /// Turning test after walking (B).
    pub after_walking: f64,
    /// Turning test after more turning (C).
    pub after_turning: f64,
    /// Walking one-ahead over the last `test` motor firings of B that
    /// were not stills.
    pub walking_one: f64,
    /// Weight distance learning turning moved it from the start.
    pub moved_learning: f64,
    /// Weight distance walking moved it from the end of A.
    pub moved_walking: f64,
    /// Weight distance more turning moved it from the end of A.
    pub moved_turning: f64,
}

/// Lives `r` on `seed`.
pub fn retain(r: &Retention, seed: u64) -> Result<Kept, NetError> {
    let mut world = World::new(Stage::Walking, seed);
    let mut learner = Learner::new(
        Memory::Context,
        FEATURES + SIDES,
        world.motors(),
        r.rate,
        seed ^ 0x5eed,
    )?;
    let start = learner.params();
    if r.stiffness.is_some() {
        learner.gather_stiffness();
    }
    let mut turner = Driver::turning(&world, seed ^ 0xd21e);
    train(&mut learner, &mut world, &mut turner, r.turning);
    let after_a = learner.clone();
    let test_world = world.clone();
    let test = |l: &Learner| turning_test(l, &test_world, seed ^ 0x7e57, r.test).right;

    let mut walker = learner.clone();
    if let Some(strength) = r.stiffness {
        walker.hold_stiffness(strength);
    }
    let mut walk_world = world.clone();
    let mut driver = Driver::new(&walk_world, seed ^ 0xa1c);
    let hits = train(&mut walker, &mut walk_world, &mut driver, r.walking);

    let mut more = learner;
    train(&mut more, &mut world, &mut turner, r.walking);

    let a = after_a.params();
    let walked = turning_test(&walker, &test_world, seed ^ 0x7e57, r.test);
    Ok(Kept {
        before: test(&after_a),
        misplaced: walked.misplaced,
        after_walking: walked.right,
        after_turning: test(&more),
        walking_one: rate(&hits[hits.len().saturating_sub(r.test)..]),
        moved_learning: distance(&start, &a),
        moved_walking: distance(&a, &walker.params()),
        moved_turning: distance(&a, &more.params()),
    })
}

/// Lives `r` on every seed, in parallel, results in seed order.
pub fn retain_seeds(r: &Retention, seeds: &[u64]) -> Result<Vec<Kept>, NetError> {
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut out = Vec::with_capacity(seeds.len());
    for chunk in seeds.chunks(workers) {
        let kept = std::thread::scope(|s| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|&seed| s.spawn(move || retain(r, seed)))
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
                .collect::<Result<Vec<_>, NetError>>()
        })?;
        out.extend(kept);
    }
    Ok(out)
}

/// Learns online for `steps` steps; returns, for each motor firing that
/// was not a still, whether its next view was predicted right.
fn train(learner: &mut Learner, world: &mut World, driver: &mut Driver, steps: usize) -> Vec<bool> {
    let mut hits = Vec::new();
    let mut sense = world.percept(true);
    for _ in 0..steps {
        let (motor, stared) = driver.drive();
        let [guess, _] = learner.imagine(&sense, motor, motor);
        world.fire(motor);
        let next = world.percept(true);
        if stared.is_some() {
            hits.push(nearest(world.looks(), &guess) == world.faced());
        }
        learner.learn(&sense, motor, &next);
        sense = next;
    }
    hits
}

/// A turning test's result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Test {
    /// Share of turns whose next view was predicted right.
    pub right: f64,
    /// Share of misses that guessed a view the test never showed.
    pub misplaced: f64,
}

/// How a frozen copy of `learner` predicts the view after each turn, on a
/// turning-only episode of `steps` steps from `world`. The same `world`
/// and `seed` give the same episode every time.
pub fn turning_test(learner: &Learner, world: &World, seed: u64, steps: usize) -> Test {
    let mut learner = learner.clone();
    learner.rest();
    let mut world = world.clone();
    let mut driver = Driver::turning(&world, seed);
    let mut turns = Vec::new();
    let mut sense = world.percept(true);
    for _ in 0..steps {
        let (motor, stared) = driver.drive();
        let [guess, _] = learner.imagine(&sense, motor, motor);
        world.fire(motor);
        let next = world.percept(true);
        if stared.is_some() {
            turns.push((nearest(world.looks(), &guess), world.faced()));
        }
        learner.observe(&sense, motor);
        sense = next;
    }
    let shown: Vec<usize> = turns.iter().map(|&(_, truth)| truth).collect();
    let misses: Vec<bool> = turns
        .iter()
        .filter(|(guess, truth)| guess != truth)
        .map(|(guess, _)| !shown.contains(guess))
        .collect();
    Test {
        right: rate(&turns.iter().map(|(g, t)| g == t).collect::<Vec<_>>()),
        misplaced: rate(&misses),
    }
}

fn rate(hits: &[bool]) -> f64 {
    if hits.is_empty() {
        return 0.0;
    }
    hits.iter().filter(|&&h| h).count() as f64 / hits.len() as f64
}

/// Euclidean distance between two weight vectors of the same net.
fn distance(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f64>()
        .sqrt()
}

// ---- Clones: does the clone learner forget? (docs/retention § Clones) ----

/// Forked-control driver seeds, apart from every stream `walls::live` uses.
const K1_SALT: u64 = 0x4b31;
const K2_SALT: u64 = 0x4b32;

/// One seed's results for the clone learner (`docs/retention` § Clones).
/// Turning and walking scores are frozen-test shares right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CloneKept {
    /// Turning test after A, after B and after C of the life.
    pub turning: [f64; 3],
    /// Turning test of K1 at the step counts of L after B and after C.
    pub turning_k1: [f64; 2],
    /// Walls-down walking test after B and after C of the life.
    pub walking: [Walk; 2],
    /// Walls-down walking test of K2 (step count of L after C).
    pub walking_k2: Walk,
    /// docs/walls's walls-up walking test after B and after C (reported).
    pub walls_up: [f64; 2],
    /// Weights moved, `[life, control]`, from the fork point: M1 (from A,
    /// L after B vs K1 at 420k), M2 (from B, L after C vs K2), M3 (from A,
    /// L after C vs K1 at 820k).
    pub moved: [[f64; 2]; 3],
    /// Count mass added from the fork point, `[life, control]`, on the
    /// same rows, columns and motors as `moved` (reported only, D124).
    pub added: [[f64; 2]; 3],
    /// Count mass those rows held at each mark's fork point, prior
    /// excluded: A for M1 and M3, B for M2.
    pub held: [f64; 3],
    /// Views known after A, after B and after C.
    pub views: [usize; 3],
}

/// Lives the clone learner through `life`'s stages on `seed`, with the
/// forked controls K1 and K2. The life is `walls::live`'s, step for step.
pub fn retain_clones(life: &Life, seed: u64) -> CloneKept {
    let mut world = World::new(Stage::Walls, seed);
    let mut l = walls::learner(life, &world, seed);
    let mut sense = world.percept(true);
    l.start(&sense);
    let mut turner = Driver::turning(&world, seed ^ 0xd21e);
    walls::learn(&mut l, &mut world, &mut turner, life.turning, &mut sense);
    let test_world = world.clone();
    let turn = |c: &Clones| walls::turning_test(c, &test_world, seed ^ 0x7e57, life.test);
    let walk = |c: &Clones| walls::walking_test_down(c, &test_world, seed ^ 0xa1c, life.test);
    let up = |c: &Clones| walls::walking_test(c, &test_world, seed ^ 0xa1c, life.test);

    let after_a = l.clone();
    let mut k1 = Fork::new(&l, &world, &sense, Driver::turning(&world, seed ^ K1_SALT));
    k1.learn(life.walking);
    let k1_b = k1.clones.clone();
    k1.learn(life.walls);

    let mut walker = Driver::new(&world, seed ^ 0xa1c);
    walls::learn(&mut l, &mut world, &mut walker, life.walking, &mut sense);
    let after_b = l.clone();
    let mut k2 = Fork::new(&l, &world, &sense, Driver::new(&world, seed ^ K2_SALT));
    k2.learn(life.walls);

    world.raise_walls();
    walls::learn(&mut l, &mut world, &mut walker, life.walls, &mut sense);

    let turned: Vec<usize> = {
        let forward = world.forward_motor();
        (0..world.motors())
            .filter(|&m| Some(m) != forward)
            .collect()
    };
    let all: Vec<usize> = (0..world.motors()).collect();
    let moved = |from: &Clones, to: [&Clones; 2], motors: &[usize]| {
        let n = from.size();
        let base = from.weights(n, motors);
        to.map(|c| distance(&base, &c.weights(n, motors)))
    };
    let added = |from: &Clones, to: [&Clones; 2], motors: &[usize]| {
        let n = from.size();
        let base = from.mass(n, motors);
        to.map(|c| c.mass(n, motors) - base)
    };
    CloneKept {
        turning: [turn(&after_a), turn(&after_b), turn(&l)],
        turning_k1: [turn(&k1_b), turn(&k1.clones)],
        walking: [walk(&after_b), walk(&l)],
        walking_k2: walk(&k2.clones),
        walls_up: [up(&after_b), up(&l)],
        moved: [
            moved(&after_a, [&after_b, &k1_b], &turned),
            moved(&after_b, [&l, &k2.clones], &all),
            moved(&after_a, [&l, &k1.clones], &turned),
        ],
        added: [
            added(&after_a, [&after_b, &k1_b], &turned),
            added(&after_b, [&l, &k2.clones], &all),
            added(&after_a, [&l, &k1.clones], &turned),
        ],
        held: [
            after_a.mass(after_a.size(), &turned),
            after_b.mass(after_b.size(), &all),
            after_a.mass(after_a.size(), &turned),
        ],
        views: [after_a.views(), after_b.views(), l.views()],
    }
}

/// A forked control: a copy of the learner, its world and its last
/// percept, learning on with its own driver.
struct Fork {
    clones: Clones,
    world: World,
    sense: Vec<f64>,
    driver: Driver,
}

impl Fork {
    fn new(clones: &Clones, world: &World, sense: &[f64], driver: Driver) -> Self {
        Self {
            clones: clones.clone(),
            world: world.clone(),
            sense: sense.to_vec(),
            driver,
        }
    }

    fn learn(&mut self, steps: usize) {
        let Fork {
            clones,
            world,
            sense,
            driver,
        } = self;
        walls::learn(clones, world, driver, steps, sense);
    }
}

/// [`retain_clones`] on every seed, in parallel, results in seed order.
pub fn retain_clones_seeds(life: &Life, seeds: &[u64]) -> Vec<CloneKept> {
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut out = Vec::with_capacity(seeds.len());
    for chunk in seeds.chunks(workers) {
        std::thread::scope(|s| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|&seed| s.spawn(move || retain_clones(life, seed)))
                .collect();
            for h in handles {
                out.push(h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)));
            }
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn learner(world: &World) -> Learner {
        Learner::new(Memory::Context, FEATURES + SIDES, world.motors(), 0.05, 9)
            .expect("valid shape")
    }

    #[test]
    fn turning_driver_never_steps_forward() {
        let mut world = World::new(Stage::Walking, 3);
        let mut driver = Driver::turning(&world, 4);
        for _ in 0..2_000 {
            world.fire(driver.drive().0);
            assert_eq!(world.at(), None);
        }
    }

    #[test]
    fn turning_test_is_repeatable_and_learns_nothing() {
        let world = World::new(Stage::Walking, 5);
        let l = learner(&world);
        let before = l.params();
        let first = turning_test(&l, &world, 6, 500);
        assert_eq!(first, turning_test(&l, &world, 6, 500));
        assert_eq!(l.params(), before);
    }

    #[test]
    fn learning_turning_beats_a_newborn_on_the_test() {
        let mut world = World::new(Stage::Walking, 7);
        let newborn = learner(&world);
        let mut l = newborn.clone();
        let mut driver = Driver::turning(&world, 8);
        let test_world = world.clone();
        train(&mut l, &mut world, &mut driver, 8_000);
        let score = |l: &Learner| turning_test(l, &test_world, 10, 1_000).right;
        assert!(score(&l) > score(&newborn) + 0.3);
    }

    fn quick(stiffness: Option<f64>) -> Retention {
        Retention {
            turning: 2_000,
            walking: 2_000,
            test: 300,
            rate: 0.05,
            stiffness,
        }
    }

    #[test]
    fn zero_stiffness_is_the_plain_learner() {
        let plain = retain(&quick(None), 11).expect("valid shape");
        assert_eq!(retain(&quick(Some(0.0)), 11).expect("valid shape"), plain);
    }

    #[test]
    fn stiffness_shrinks_how_far_walking_moves_the_weights() {
        let plain = retain(&quick(None), 12).expect("valid shape");
        let stiff = retain(&quick(Some(30.0)), 12).expect("valid shape");
        assert!(stiff.moved_walking < plain.moved_walking);
        assert_eq!(stiff.before, plain.before);
        assert_eq!(stiff.moved_turning, plain.moved_turning);
    }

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
    fn clone_life_is_the_walls_life() {
        let life = short();
        let kept = retain_clones(&life, 4);
        let walled = walls::live(&life, 4);
        assert_eq!(kept.turning[1..], walled.turning);
        assert_eq!(kept.walls_up, walled.walking);
        assert_eq!(kept, retain_clones(&life, 4));
    }

    #[test]
    fn clone_scores_are_shares_and_controls_move_less_than_new_stages() {
        let k = retain_clones(&short(), 5);
        let shares = [
            &k.turning[..],
            &k.turning_k1[..],
            &k.walls_up[..],
            &[k.walking[0].kept, k.walking[1].all, k.walking_k2.kept][..],
        ]
        .concat();
        assert!(shares.iter().all(|x| (0.0..=1.0).contains(x)));
        assert!(k.views[0] <= k.views[1] && k.views[1] <= k.views[2]);
        assert!(k.moved[1][0] > k.moved[1][1]);
    }

    #[test]
    fn distance_is_euclidean() {
        assert!((distance(&[0.0, 0.0], &[3.0, 4.0]) - 5.0).abs() < 1e-12);
    }
}
