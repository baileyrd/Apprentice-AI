//! Mushroom route in the grid (docs/routing § Mushroom route, D86): lives a
//! bush life with the mushroom wired in (no table, so its routes carry)
//! beside the same life without it. Reported, not judged: spent seeds only.

use std::process::ExitCode;

use apprentice::apprentice::{Apprentice, Drives};
use apprentice::life::{self, Learner};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;
use apprentice::mushroom::Wiring;
use apprentice::sim::Event;

const USAGE: &str = "\
usage: mushroom_grid [--from SEED] [--seeds N] [--steps S]

Spent seeds FROM..FROM+N-1 (default 101..110). Lives S bush steps (default
20,000) with the mushroom on (no table) and off.";

struct Args {
    from: u64,
    seeds: u64,
    steps: usize,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        from: 101,
        seeds: 10,
        steps: 20_000,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = |e: std::num::ParseIntError| format!("{flag}: {e}");
        match flag.as_str() {
            "--from" => a.from = value.parse().map_err(bad)?,
            "--seeds" => a.seeds = value.parse().map_err(bad)?,
            "--steps" => a.steps = value.parse().map_err(bad)?,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    Ok(a)
}

/// What one life did.
struct Tally {
    sleeps: u32,
    meals: u32,
    /// Tries to eat where there was nothing.
    futile: u32,
    /// Share of the mushroom's weights moved from 1; `None` without one.
    moved: Option<f64>,
}

fn live(seed: u64, steps: usize, on: bool) -> Result<Tally, String> {
    let model = Memory::new(Rates::default(), Recall::default());
    // Off means no mushroom, not the default's felt one (D95).
    let mut mind: Learner =
        Apprentice::with_model(Drives::default(), model, seed).without_mushroom();
    if on {
        mind = mind.mushroom(Wiring::new(seed));
    }
    let mut futile = 0;
    let stay = life::live_watched(&mut mind, life::bushes(), seed, steps, |_, _, o, _| {
        futile += u32::from(o.event == Event::AteNothing);
    })
    .map_err(|e| e.to_string())?;
    let moved = mind.wired().map(|m| {
        let (approach, avoid) = m.weights();
        let all = approach.len() + avoid.len();
        let n = approach.iter().chain(avoid).filter(|&&w| w != 1.0).count();
        n as f64 / all as f64
    });
    Ok(Tally {
        sleeps: stay.sleeps,
        meals: stay.meals,
        futile,
        moved,
    })
}

fn run(a: &Args) -> Result<(), String> {
    println!("seed  meals on/off   futile eats on/off  sleeps on/off  weights moved");
    let (mut on_sum, mut off_sum) = ([0u64; 3], [0u64; 3]);
    for seed in a.from..a.from + a.seeds {
        let on = live(seed, a.steps, true)?;
        let off = live(seed, a.steps, false)?;
        println!(
            "{seed:>4}  {:>6}/{:<6}  {:>6}/{:<6}       {:>5}/{:<5}    {:.4}",
            on.meals,
            off.meals,
            on.futile,
            off.futile,
            on.sleeps,
            off.sleeps,
            on.moved.unwrap_or(0.0)
        );
        for (sum, t) in [(&mut on_sum, &on), (&mut off_sum, &off)] {
            sum[0] += u64::from(t.meals);
            sum[1] += u64::from(t.futile);
            sum[2] += u64::from(t.sleeps);
        }
    }
    let n = a.seeds.max(1) as f64;
    let mean = |s: [u64; 3]| s.map(|v| v as f64 / n);
    let (on, off) = (mean(on_sum), mean(off_sum));
    println!(
        "mean  {:>6.1}/{:<6.1}  {:>6.1}/{:<6.1}       {:>5.1}/{:<5.1}",
        on[0], off[0], on[1], off[1], on[2], off[2]
    );
    Ok(())
}

fn main() -> ExitCode {
    match parse().and_then(|a| run(&a)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}
