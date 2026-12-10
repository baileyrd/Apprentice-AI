//! Hippocampus step 1 (card #1185, D173, docs/hippo): the clone learner
//! over the 3x3 view watches a bush life and scores its next-view forecast
//! beside the believed map's on the same steps. Reported, not judged: spent
//! seeds only. Also checks H1: behaviour with it on is the same as off.

use std::process::ExitCode;

use apprentice::apprentice::{Apprentice, Drives};
use apprentice::clones::Settings;
use apprentice::hippo::{Hippo, SETTINGS, Tally};
use apprentice::judge::Interval;
use apprentice::life::{self, Learner};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;

const USAGE: &str = "\
usage: hippo [--from SEED] [--seeds N] [--steps S] [--window W] [--recruit R]

Spent seeds FROM..FROM+N-1 (default 101..110). Lives S bush steps (default
6,000) with the clone learner watching and without; reports wrong view cells
in the first and last W steps (default 1,000), clones vs the believed map.";

struct Args {
    from: u64,
    seeds: u64,
    steps: usize,
    window: usize,
    recruit: f64,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        from: 101,
        seeds: 10,
        steps: 6_000,
        window: 1_000,
        recruit: SETTINGS.recruit,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = |e: std::num::ParseIntError| format!("{flag}: {e}");
        match flag.as_str() {
            "--from" => a.from = value.parse().map_err(bad)?,
            "--seeds" => a.seeds = value.parse().map_err(bad)?,
            "--steps" => a.steps = value.parse().map_err(bad)?,
            "--window" => a.window = value.parse().map_err(bad)?,
            "--recruit" => a.recruit = value.parse().map_err(|e| format!("{flag}: {e}"))?,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    if 2 * a.window > a.steps {
        return Err("--window: the two windows must not overlap".into());
    }
    Ok(a)
}

/// What one life showed: behaviour, and the errors in each window.
struct Life {
    behaviour: (u32, u32, u32, u32),
    first: Tally,
    last: Tally,
}

fn live(a: &Args, seed: u64, watching: bool) -> Result<Life, String> {
    let model = Memory::new(Rates::default(), Recall::default());
    let mut mind: Learner = Apprentice::with_model(Drives::default(), model, seed);
    if watching {
        mind = mind.hippocampus(Hippo::with(
            Settings {
                recruit: a.recruit,
                ..SETTINGS
            },
            seed,
        ));
    }
    let tally = |m: &Learner| m.hippo().map(|h| h.tally()).unwrap_or_default();
    let (mut t, mut at_first, mut at_start) = (0, Tally::default(), Tally::default());
    let stay = life::live_watched(&mut mind, life::bushes(), seed, a.steps, |m, _, _, _| {
        t += 1;
        if t == a.window {
            at_first = tally(m);
        }
        if t == a.steps - a.window {
            at_start = tally(m);
        }
    })
    .map_err(|e| e.to_string())?;
    let end = tally(&mind);
    Ok(Life {
        behaviour: (stay.sleeps, stay.meals, stay.hopes, stay.futile),
        first: at_first,
        last: end.since(at_start),
    })
}

fn run(a: &Args) -> Result<(), String> {
    println!(
        "seed  behaviour identical  wrong cells/step first W: clones map   last W: clones map   (never-sighted cells/step: n clones map)"
    );
    let mut windows: [Vec<Tally>; 2] = [vec![], vec![]];
    let mut same = true;
    let seeds: Vec<u64> = (a.from..a.from + a.seeds).collect();
    let lives: Vec<Result<(Life, Life), String>> = std::thread::scope(|s| {
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
        let chunks: Vec<_> = seeds.chunks(seeds.len().div_ceil(workers).max(1)).collect();
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|c| {
                s.spawn(move || {
                    c.iter()
                        .map(|&seed| Ok((live(a, seed, true)?, live(a, seed, false)?)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| {
                h.join()
                    .unwrap_or_else(|_| vec![Err("a worker panicked".to_string())])
            })
            .collect()
    });
    for (seed, pair) in seeds.iter().zip(lives) {
        let (on, off) = pair?;
        let identical = on.behaviour == off.behaviour;
        same &= identical;
        let per = |t: &Tally| {
            let n = t.steps.max(1) as f64;
            (t.clones as f64 / n, t.map as f64 / n)
        };
        let (f, l) = (per(&on.first), per(&on.last));
        println!(
            "{seed:>4}  {:<9}  {:.3} {:.3}   {:.3} {:.3}",
            identical, f.0, f.1, l.0, l.1
        );
        windows[0].push(on.first);
        windows[1].push(on.last);
    }
    println!("H1 behaviour identical on all seeds: {same}");
    for (name, ts) in ["first", "last"].iter().zip(&windows) {
        let wrong = |f: fn(&Tally) -> u64| ts.iter().map(|t| f(t) as f64).collect::<Vec<_>>();
        let (map, clones) = (wrong(|t| t.map), wrong(|t| t.clones));
        let change = Interval::change(&map, &clones).map_err(|e| e.to_string())?;
        let diffs: Vec<f64> = clones.iter().zip(&map).map(|(c, m)| c - m).collect();
        let raw = Interval::mean(&diffs).map_err(|e| e.to_string())?;
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        println!(
            "H3 {name} {}: wrong cells map {:.1} clones {:.1}; clones vs map {:+.1}% [{:+.1}%, {:+.1}%], raw {:+.1} [{:+.1}, {:+.1}]",
            a.window,
            mean(&map),
            mean(&clones),
            100.0 * change.mid,
            100.0 * change.lo,
            100.0 * change.hi,
            raw.mid,
            raw.lo,
            raw.hi
        );
        let (u, uc, um) = (
            wrong(|t| t.unseen),
            wrong(|t| t.unseen_clones),
            wrong(|t| t.unseen_map),
        );
        println!(
            "     never-sighted cells {:.1}: clones wrong {:.1}, map (guesses empty) wrong {:.1}",
            mean(&u),
            mean(&uc),
            mean(&um)
        );
    }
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
