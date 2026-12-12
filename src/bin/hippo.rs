//! Hippocampus step 1 (card #1185, D176, docs/hippo): the clone learner
//! over the 3x3 view watches a life and scores its next-view forecast
//! beside the believed map's on the same steps. Reported, not judged: spent
//! seeds only. H1: behaviour with it on is the same as off (all modes).
//! H3: plain lives. H4: a mid-life change, and the carry harness.

use std::process::ExitCode;

use apprentice::apprentice::{Apprentice, Drives};
use apprentice::carry::{self, Plan};
use apprentice::clones::Settings;
use apprentice::episode::After;
use apprentice::hippo::{Hippo, SETTINGS, Tally};
use apprentice::judge::Interval;
use apprentice::life::{self, Learner, Setting};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;
use apprentice::world::Cell;

const USAGE: &str = "\
usage: hippo [--mode plain|walls|food|carry] [--from SEED] [--seeds N]
             [--steps S] [--window W] [--recruit R]

Spent seeds FROM..FROM+N-1 (default 101..110). Lives with the clone learner
watching and without; reports wrong view cells, clones vs the believed map.
plain: S bush steps (default 6,000), first and last W steps (default 1,000).
walls|food: the same life, half the walls (or all the food) moved at S/2;
  windows are the W steps before and after the change.
carry: D114's baseline plan; the unseen world's first W steps, an apprentice
  raised in four bush worlds (E) vs a newborn (N).";

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Plain,
    Walls,
    Food,
    Carry,
}

struct Args {
    mode: Mode,
    from: u64,
    seeds: u64,
    steps: usize,
    window: usize,
    recruit: f64,
}

/// The report modes watch an apprentice with the clone prior off (D1/H1: a pure watcher).
fn plain() -> Recall {
    Recall {
        clone_prior: None,
        ..Recall::default()
    }
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        mode: Mode::Plain,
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
            "--mode" => {
                a.mode = match value.as_str() {
                    "plain" => Mode::Plain,
                    "walls" => Mode::Walls,
                    "food" => Mode::Food,
                    "carry" => Mode::Carry,
                    _ => return Err(format!("unknown mode {value}")),
                }
            }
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

type Behaviour = (u32, u32, u32, u32);
/// Behaviour on and off, and the windows scored when on.
type Row = (Behaviour, Behaviour, [Tally; 2]);

/// What one life showed: behaviour, and the errors in its two windows.
struct Life {
    behaviour: Behaviour,
    windows: [Tally; 2],
}

fn mind(a: &Args, seed: u64, watching: bool) -> Learner {
    let model = Memory::new(Rates::default(), plain());
    let mind: Learner = Apprentice::with_model(Drives::default(), model, seed);
    if !watching {
        return mind;
    }
    let settings = Settings {
        recruit: a.recruit,
        ..SETTINGS
    };
    mind.hippocampus(Hippo::with(settings, seed))
}

fn tally(m: &Learner) -> Tally {
    m.hippo().map(|h| h.tally()).unwrap_or_default()
}

/// A bush life of `a.steps`; `change` (if any) happens at the half.
fn live(a: &Args, seed: u64, watching: bool) -> Result<Life, String> {
    let mut m = mind(a, seed, watching);
    let half = a.steps / 2;
    // Tallies at the four edges of the two windows.
    let edges = match a.mode {
        Mode::Plain => [0, a.window, a.steps - a.window, a.steps],
        _ => [half - a.window, half, half, half + a.window],
    };
    let mut marks = [Tally::default(); 4];
    let mut t = 0;
    let stops: &[usize] = if matches!(a.mode, Mode::Walls | Mode::Food) {
        &[half]
    } else {
        &[]
    };
    let stay = life::live_tuned(
        &mut m,
        life::bushes(),
        seed,
        a.steps,
        stops,
        |_, _, sim| {
            if a.mode == Mode::Walls {
                sim.move_walls(sim.grid().positions_of(Cell::Wall).len() / 2);
            } else if a.mode == Mode::Food {
                sim.move_food();
            }
        },
        |m, _, _, _| {
            t += 1;
            for (mark, &edge) in marks.iter_mut().zip(&edges) {
                if t == edge {
                    *mark = tally(m);
                }
            }
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(Life {
        behaviour: (stay.sleeps, stay.meals, stay.hopes, stay.futile),
        windows: [marks[1].since(marks[0]), marks[3].since(marks[2])],
    })
}

/// Carry (D114): first `window` steps of the unseen world, raised vs newborn.
fn carried(a: &Args, seed: u64, watching: bool) -> Result<(Behaviour, [Tally; 2]), String> {
    let plan = Plan::baseline();
    let setting = Setting::from(plain());
    let mut out = [Tally::default(); 2];
    let mut behaviour = (0, 0, 0, 0);
    for (i, raised) in [true, false].into_iter().enumerate() {
        let mut m = setting.mind(seed);
        if watching {
            m = m.hippocampus(Hippo::with(
                Settings {
                    recruit: a.recruit,
                    ..SETTINGS
                },
                seed,
            ));
        }
        if raised {
            for w in 0..life::UPBRINGING {
                life::live(&mut m, life::bushes(), seed + 100 * w, life::WORLD_STEPS)
                    .map_err(|e| e.to_string())?;
            }
        }
        let (mut t, mut start, mut end) = (0, tally(&m), Tally::default());
        let window = a.window;
        let mut look = After(|m: &Learner, _: &_, _: &_| {
            t += 1;
            if t == window {
                end = tally(m);
            }
        });
        let seen =
            carry::unseen_watched(&plan, &mut m, seed, &mut look).map_err(|e| e.to_string())?;
        out[i] = end.since(std::mem::take(&mut start));
        behaviour.0 += seen.sleeps;
        behaviour.1 += seen.meals;
        behaviour.2 += seen.first_sights;
    }
    Ok((behaviour, out))
}

fn run(a: &Args) -> Result<(), String> {
    let (names, per) = match a.mode {
        Mode::Plain => (["first", "last"], a.window),
        Mode::Walls | Mode::Food => (["before change", "after change"], a.window),
        Mode::Carry => (["raised (E)", "newborn (N)"], a.window),
    };
    println!(
        "seed  identical  wrong cells/step {} (clones map)  {} (clones map)",
        names[0], names[1]
    );
    let seeds: Vec<u64> = (a.from..a.from + a.seeds).collect();
    let lives: Vec<Result<Row, String>> = std::thread::scope(|s| {
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
        let chunks: Vec<_> = seeds.chunks(seeds.len().div_ceil(workers).max(1)).collect();
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|c| {
                s.spawn(move || {
                    c.iter()
                        .map(|&seed| {
                            if a.mode == Mode::Carry {
                                let (on, w) = carried(a, seed, true)?;
                                let (off, _) = carried(a, seed, false)?;
                                return Ok((on, off, w));
                            }
                            let (on, off) = (live(a, seed, true)?, live(a, seed, false)?);
                            Ok((on.behaviour, off.behaviour, on.windows))
                        })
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
    let mut windows: [Vec<Tally>; 2] = [vec![], vec![]];
    let mut same = true;
    for (seed, row) in seeds.iter().zip(lives) {
        let (on, off, w) = row?;
        same &= on == off;
        let rate = |t: &Tally| {
            let n = t.steps.max(1) as f64;
            (t.clones as f64 / n, t.map as f64 / n)
        };
        let (f, l) = (rate(&w[0]), rate(&w[1]));
        println!(
            "{seed:>4}  {:<9}  {:.3} {:.3}   {:.3} {:.3}",
            on == off,
            f.0,
            f.1,
            l.0,
            l.1
        );
        windows[0].push(w[0]);
        windows[1].push(w[1]);
    }
    println!("H1 behaviour identical on all seeds: {same}");
    summarise(a, per, &names, &windows)
}

fn summarise(
    a: &Args,
    per: usize,
    names: &[&str; 2],
    windows: &[Vec<Tally>; 2],
) -> Result<(), String> {
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let err = |e: apprentice::judge::JudgeError| e.to_string();
    for (name, ts) in names.iter().zip(windows) {
        let wrong = |f: fn(&Tally) -> u64| ts.iter().map(|t| f(t) as f64).collect::<Vec<_>>();
        let (map, clones) = (wrong(|t| t.map), wrong(|t| t.clones));
        let change = Interval::change(&map, &clones).map_err(err)?;
        let diffs: Vec<f64> = clones.iter().zip(&map).map(|(c, m)| c - m).collect();
        let raw = Interval::mean(&diffs).map_err(err)?;
        println!(
            "{name} {per}: wrong cells map {:.1} clones {:.1}; clones vs map {:+.1}% [{:+.1}%, {:+.1}%], raw {:+.1} [{:+.1}, {:+.1}]",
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
    if a.mode == Mode::Carry {
        let diff = |f: fn(&Tally) -> u64| -> Result<Interval, String> {
            let n: Vec<f64> = windows[1].iter().map(|t| f(t) as f64).collect();
            let e: Vec<f64> = windows[0].iter().map(|t| f(t) as f64).collect();
            Interval::change(&n, &e).map_err(err)
        };
        for (what, f) in [
            ("clones", (|t: &Tally| t.clones) as fn(&Tally) -> u64),
            ("map", |t| t.map),
        ] {
            let c = diff(f)?;
            println!(
                "carry {what}: raised vs newborn wrong cells {:+.1}% [{:+.1}%, {:+.1}%]",
                100.0 * c.mid,
                100.0 * c.lo,
                100.0 * c.hi
            );
        }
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
