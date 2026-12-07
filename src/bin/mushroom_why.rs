//! Why the mushroom route starves the apprentice (docs/mushroom-why/README.md). A
//! diagnostic, not a verdict: spent seeds only, defaults unchanged.
//!
//! Three arms per seed, same bush life: the mushroom off; on (every route,
//! as `mushroom_grid`); on with route 23 (reward) cut, so its drive stays 0.
//! For the off and on arms it traces, per window of steps: the reward the mushroom
//! learned from on each eat (split by food or nothing underfoot), its mean
//! weights, and its drive when standing on food, with how often it ate there.
//!
//! `--tune` instead runs card #1701's pinned tuning (docs/mushroom-felt,
//! D87): the mushroom taught from felt at each weight, against off.

use std::process::ExitCode;

use apprentice::apprentice::{Apprentice, Drives};
use apprentice::body::Observation;
use apprentice::life::{self, Learner};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;
use apprentice::mushroom::{Teach, Wiring, percept};
use apprentice::routing::{Route, Table};
use apprentice::sim::{Event, Sim};
use apprentice::world::Cell;

const USAGE: &str = "\
usage: mushroom_why [--tune | --felt] [--from SEED] [--seeds N] [--steps S] [--window W]

Spent seeds FROM..FROM+N-1 (default 101..110), S bush steps (default 20,000),
traced in windows of W steps (default 2,000). --tune: docs/mushroom-felt's
weight tuning (felt teaching, weights 1.0, 0.5, 0.25) instead of the trace.
--felt: the trace with the on arm taught from felt at weight 1.0 (D88).";

/// The weights tried by `--tune`, largest first (docs/mushroom-felt).
const WEIGHTS: [f64; 3] = [1.0, 0.5, 0.25];

struct Args {
    from: u64,
    seeds: u64,
    steps: usize,
    window: usize,
    tune: bool,
    /// Trace the felt-taught mushroom in place of D86's (docs/mushroom-felt).
    felt: bool,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        from: 101,
        seeds: 10,
        steps: 20_000,
        window: 2_000,
        tune: false,
        felt: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        if flag == "--tune" {
            a.tune = true;
            continue;
        }
        if flag == "--felt" {
            a.felt = true;
            continue;
        }
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = |e: std::num::ParseIntError| format!("{flag}: {e}");
        match flag.as_str() {
            "--from" => a.from = value.parse().map_err(bad)?,
            "--seeds" => a.seeds = value.parse().map_err(bad)?,
            "--steps" => a.steps = value.parse().map_err(bad)?,
            "--window" => a.window = value.parse().map_err(bad)?,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    if a.window == 0 {
        return Err("--window must be positive".into());
    }
    Ok(a)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arm {
    Off,
    On,
    /// On, route 23 cut: it sees and drives, but never learns.
    Deaf,
    /// On, taught from felt (D87) at the life's weight.
    Felt,
}

/// One window of the "on" trace, summed over seeds.
#[derive(Debug, Default, Clone, Copy)]
struct Window {
    /// Eats on food: count, negative rewards, sum of reward.
    food_eats: u32,
    food_neg: u32,
    food_reward: f64,
    /// Eats on nothing: count, negative rewards, sum of reward.
    empty_eats: u32,
    empty_neg: u32,
    empty_reward: f64,
    /// Approach weight lost (summed over units) on food eats and on
    /// empty eats.
    food_drop: f64,
    empty_drop: f64,
    /// Steps begun on food, those that ate, and the drive summed over them.
    on_food: u32,
    ate_food: u32,
    food_drive: f64,
    /// Weight means at the window's end, summed over seeds.
    approach: f64,
    avoid: f64,
    /// Share of approach weights at exactly 0, summed over seeds.
    dead: f64,
    sleeps: u32,
}

struct Life {
    meals: u32,
    sleeps: u32,
    windows: Vec<Window>,
    /// Some avoid weight ended below 1.0.
    avoid_moved: bool,
}

fn mind(seed: u64, arm: Arm, weight: f64) -> Learner {
    let model = Memory::new(Rates::default(), Recall::default());
    // Every arm starts with no mushroom, not the default's felt one (D95).
    let a: Learner = Apprentice::with_model(Drives::default(), model, seed).without_mushroom();
    match arm {
        Arm::Off => a,
        Arm::On => a.mushroom(Wiring::new(seed)),
        // Route 23 cut: today's table lists it since D95.
        Arm::Deaf => a
            .mushroom(Wiring::new(seed))
            .routed(Table::today().without(Route::RewardToMushroom)),
        Arm::Felt => a.mushroom(Wiring {
            weight,
            teach: Teach::Felt,
            ..Wiring::new(seed)
        }),
    }
}

/// What the next step starts from: on food, and the drive the planner adds.
fn ahead(mind: &Learner, obs: &Observation) -> (bool, f64) {
    let drive = mind.wired().map_or(0.0, |m| m.learner.drive(&percept(obs)));
    (obs.here() == Cell::Food, drive)
}

/// Sum of the mushroom's approach weights; 0 without one.
fn approach_sum(mind: &Learner) -> f64 {
    mind.wired().map_or(0.0, |m| m.weights().0.iter().sum())
}

fn live(seed: u64, steps: usize, window: usize, arm: Arm, weight: f64) -> Result<Life, String> {
    let mut m = mind(seed, arm, weight);
    let config = life::bushes();
    let first = Sim::new(life::bushes(), seed).map_err(|e| e.to_string())?;
    let mut next = ahead(&m, &first.observe());
    let mut windows = vec![Window::default(); steps.div_ceil(window)];
    let mut t = 0usize;
    let mut held = approach_sum(&m);
    let mut before = first.observe().energy;
    let stay = life::live_watched(&mut m, config, seed, steps, |mind, sim, o, _| {
        let w = &mut windows[t / window];
        let (on_food, drive) = next;
        // What the mushroom learned from: the forecast error (D86), or the
        // energy felt for the felt arm (D87).
        let signal = match arm {
            Arm::Felt => f64::from(o.energy) - f64::from(before),
            _ => mind.signals().reward,
        };
        before = o.energy;
        let reward = signal / Drives::default().scale;
        let now = approach_sum(mind);
        let drop = held - now;
        held = now;
        // A sleep reset teaches nothing (`feel` returns early), so the felt
        // arm leaves it out of the reward statistics; other arms unchanged.
        let counts = !(arm == Arm::Felt && o.slept);
        match o.event {
            Event::Ate if counts => {
                w.food_drop += drop;
                w.food_eats += 1;
                w.food_neg += u32::from(reward < 0.0);
                w.food_reward += reward;
            }
            Event::AteNothing if counts => {
                w.empty_drop += drop;
                w.empty_eats += 1;
                w.empty_neg += u32::from(reward < 0.0);
                w.empty_reward += reward;
            }
            _ => {}
        }
        if on_food {
            w.on_food += 1;
            w.ate_food += u32::from(o.event == Event::Ate);
            w.food_drive += drive;
        }
        w.sleeps += u32::from(o.slept);
        t += 1;
        let end = t.is_multiple_of(window) || t == steps;
        if let (true, Some(wired)) = (end, mind.wired()) {
            let (ap, av) = wired.weights();
            let n = ap.len().max(1) as f64;
            w.approach += ap.iter().sum::<f64>() / n;
            w.avoid += av.iter().sum::<f64>() / n;
            w.dead += ap.iter().filter(|&&x| x == 0.0).count() as f64 / n;
        }
        next = ahead(mind, &sim.observe());
    })
    .map_err(|e| e.to_string())?;
    let avoid_moved = m
        .wired()
        .is_some_and(|w| w.weights().1.iter().any(|&x| x < 1.0));
    Ok(Life {
        meals: stay.meals,
        sleeps: stay.sleeps,
        windows,
        avoid_moved,
    })
}

fn ratio(a: f64, b: u32) -> f64 {
    if b == 0 { f64::NAN } else { a / f64::from(b) }
}

fn report(arm: Arm, trace: &[Window], window: usize, seeds: f64) {
    println!(
        "\n{arm:?} trace, summed over seeds (drive and weights are means)\n\
         steps        food eats  neg  mean r | empty eats  neg  mean r | \
         on food  ate%  drive | approach  avoid  dead  | lost food/empty | sleeps"
    );
    for (i, w) in trace.iter().enumerate() {
        println!(
            "{:>5}-{:<6} {:>9} {:>4} {:>7.3} | {:>10} {:>4} {:>7.3} | \
             {:>7} {:>5.1} {:>6.3} | {:>8.3} {:>6.3} {:>5.3} | {:>6.1}/{:<7.1} | {:>6}",
            i * window,
            (i + 1) * window,
            w.food_eats,
            w.food_neg,
            ratio(w.food_reward, w.food_eats),
            w.empty_eats,
            w.empty_neg,
            ratio(w.empty_reward, w.empty_eats),
            w.on_food,
            100.0 * ratio(f64::from(w.ate_food), w.on_food),
            ratio(w.food_drive, w.on_food),
            w.approach / seeds,
            w.avoid / seeds,
            w.dead / seeds,
            w.food_drop / seeds,
            w.empty_drop / seeds,
            w.sleeps,
        );
    }
}

fn run(a: &Args) -> Result<(), String> {
    let on = if a.felt { Arm::Felt } else { Arm::On };
    let arms = [Arm::Off, on, Arm::Deaf];
    println!("seed   meals off/on/deaf      sleeps off/on/deaf");
    let mut sums = [[0u64; 2]; 3];
    let mut traces = vec![vec![Window::default(); a.steps.div_ceil(a.window)]; arms.len()];
    for seed in a.from..a.from + a.seeds {
        let mut row = vec![];
        for (k, &arm) in arms.iter().enumerate() {
            let l = live(seed, a.steps, a.window, arm, 1.0)?;
            sums[k][0] += u64::from(l.meals);
            sums[k][1] += u64::from(l.sleeps);
            for (s, w) in traces[k].iter_mut().zip(&l.windows) {
                add(s, w);
            }
            row.push(l);
        }
        println!(
            "{seed:>4}  {:>6}/{:>6}/{:>6}  {:>6}/{:>6}/{:>6}",
            row[0].meals, row[1].meals, row[2].meals, row[0].sleeps, row[1].sleeps, row[2].sleeps
        );
    }
    let n = a.seeds.max(1) as f64;
    let mean = |k: usize, i: usize| sums[k][i] as f64 / n;
    println!(
        "mean  {:>6.1}/{:>6.1}/{:>6.1}  {:>6.1}/{:>6.1}/{:>6.1}",
        mean(0, 0),
        mean(1, 0),
        mean(2, 0),
        mean(0, 1),
        mean(1, 1),
        mean(2, 1)
    );
    for (k, &arm) in arms.iter().enumerate().take(2) {
        report(arm, &traces[k], a.window, n);
    }
    Ok(())
}

/// Card #1701's pinned tuning (docs/mushroom-felt § Tuning): the largest
/// weight whose mean meals reach the off arm's lowest seed, whose mean sleeps
/// stay within its highest seed, and whose avoid weights moved on every seed.
fn tune(a: &Args) -> Result<(), String> {
    println!("seed   off meals/sleeps   felt meals/sleeps/avoid moved at weight {WEIGHTS:?}");
    let mut off = vec![];
    let mut on: Vec<Vec<Life>> = WEIGHTS.iter().map(|_| vec![]).collect();
    for seed in a.from..a.from + a.seeds {
        let o = live(seed, a.steps, a.window, Arm::Off, 1.0)?;
        print!("{seed:>4}  {:>6}/{:<6}", o.meals, o.sleeps);
        for (k, &w) in WEIGHTS.iter().enumerate() {
            let l = live(seed, a.steps, a.window, Arm::Felt, w)?;
            print!("  {:>6}/{:<5}/{}", l.meals, l.sleeps, l.avoid_moved);
            on[k].push(l);
        }
        println!();
        off.push(o);
    }
    let floor = off.iter().map(|l| l.meals).min().unwrap_or(0);
    let ceiling = off.iter().map(|l| l.sleeps).max().unwrap_or(0);

    let mean = |ls: &[Life], f: fn(&Life) -> u32| {
        ls.iter().map(|l| f64::from(f(l))).sum::<f64>() / ls.len().max(1) as f64
    };
    println!(
        "off: mean meals {:.1}, mean sleeps {:.1}; lowest seed meals {floor}, \
         highest seed sleeps {ceiling}",
        mean(&off, |l| l.meals),
        mean(&off, |l| l.sleeps)
    );
    let mut pick = None;
    for (k, &w) in WEIGHTS.iter().enumerate() {
        let (meals, sleeps) = (mean(&on[k], |l| l.meals), mean(&on[k], |l| l.sleeps));
        let moved = on[k].iter().all(|l| l.avoid_moved);
        let pass = meals >= f64::from(floor) && sleeps <= f64::from(ceiling) && moved;
        println!(
            "weight {w}: mean meals {meals:.1}, mean sleeps {sleeps:.1}, \
             avoid moved on every seed {moved}: {}",
            if pass { "passes" } else { "fails" }
        );
        if pass && pick.is_none() {
            pick = Some(w);
        }
    }
    match pick {
        Some(w) => println!("pick: weight {w}"),
        None => println!("pick: none passes, no candidate"),
    }
    Ok(())
}

fn add(s: &mut Window, w: &Window) {
    s.food_eats += w.food_eats;
    s.food_neg += w.food_neg;
    s.food_reward += w.food_reward;
    s.empty_eats += w.empty_eats;
    s.empty_neg += w.empty_neg;
    s.empty_reward += w.empty_reward;
    s.food_drop += w.food_drop;
    s.empty_drop += w.empty_drop;
    s.on_food += w.on_food;
    s.ate_food += w.ate_food;
    s.food_drive += w.food_drive;
    s.approach += w.approach;
    s.avoid += w.avoid;
    s.dead += w.dead;
    s.sleeps += w.sleeps;
}

fn main() -> ExitCode {
    match parse().and_then(|a| if a.tune { tune(&a) } else { run(&a) }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}
