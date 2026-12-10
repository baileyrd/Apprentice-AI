//! The hippocampus's forecast as the map's prior for unseen squares (card
//! #1185 step 2, D181): each seed is lived twice in the shared life of
//! `apprentice::life`, N with today's belief and P with the clone forecast
//! blended in (the hippocampus is wired in whenever it is on). Rules are in
//! docs/hippo/README.md § Step 2.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::carry::{self, Plan};
use apprentice::judge::Interval;
use apprentice::judge::Verdict;
use apprentice::life::{self, Learner, Life, Measure, Setting, lives_under};
use apprentice::memory::{ClonePrior, Recall};
use apprentice::sim::Event;

const USAGE: &str = "\
usage: hippo_prior [--long] [--seeds N] [--from SEED | --list A,B-C] [--weight W] [--floor C] [--out DIR]

Lives each seed twice (N today's belief, P clone forecast as prior for unseen
squares) and prints each mark's paired change with its 90% interval.
Defaults: seeds 101..110 (spent tuning seeds), weight 0.25, floor 0. Writes
DIR/hippo_prior.csv (default runs/hippo_prior). --long instead reads mark 6
(D181): meals after a mid-life change (food moved, half the walls moved) and
carry (raised apprentice, first 1,000 steps of an unseen bush world). Judging seeds 4701-4900 are
Nano's OK'd block (D180), spent once the judge run starts.";

type Error = Box<dyn std::error::Error>;

struct Args {
    seeds: Vec<u64>,
    prior: ClonePrior,
    out: PathBuf,
    long: bool,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let (mut count, mut from, mut list) = (10, 101, None);
    let mut prior = ClonePrior {
        weight: 0.25,
        floor: 0.0,
    };
    let mut out = PathBuf::from("runs/hippo_prior");
    let mut long = false;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if flag == "--long" {
            long = true;
            continue;
        }
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = || format!("bad {flag}: {value}");
        match flag.as_str() {
            "--seeds" => count = value.parse().map_err(|_| bad())?,
            "--from" => from = value.parse().map_err(|_| bad())?,
            "--list" => list = Some(apprentice::judge::seed_list(value)?),
            "--weight" => prior.weight = value.parse().map_err(|_| bad())?,
            "--floor" => prior.floor = value.parse().map_err(|_| bad())?,
            "--out" => out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    if count == 0 {
        return Err("--seeds must be positive".into());
    }
    let seeds = list.unwrap_or_else(|| (from..from + count).collect());
    Ok(Args {
        seeds,
        prior,
        out,
        long,
    })
}

/// A count over the bush test world (`BUSH_STEPS`) per 1,000 steps, as D181 pins mark 1.
fn per_1k(count: u32) -> f64 {
    f64::from(count) * 1000.0 / apprentice::life::BUSH_STEPS as f64
}

/// Per-seed measures, in CSV column order. First-visit loss is per first
/// sighting, in nats, over the bush test world.
const MEASURES: [Measure; 8] = [
    ("first_loss", |l| {
        l.bush.traffic.first_loss_milli as f64 / 1000.0 / (l.bush.traffic.firsts.max(1)) as f64
    }),
    ("bush_sleeps_1k", |l| per_1k(l.bush.sleeps)),
    ("bush_meals_1k", |l| per_1k(l.bush.meals)),
    ("barren_sleeps", |l| f64::from(l.barren.sleeps)),
    ("barren_meals", |l| f64::from(l.barren.meals)),
    ("raised_sleeps", |l| f64::from(l.raised.sleeps)),
    ("home_wrong_100", |l| f64::from(l.home.0)),
    ("home_wrong_300", |l| f64::from(l.home.1)),
];

type Row = (u64, Vec<Life>);
const NAMES: [&str; 2] = ["N", "P"];

fn csv(rows: &[Row]) -> String {
    let names: Vec<&str> = MEASURES.iter().map(|m| m.0).collect();
    let mut out = format!("seed,setting,{}\n", names.join(","));
    for (seed, lives) in rows {
        for (name, l) in NAMES.iter().zip(lives) {
            let values: Vec<String> = MEASURES.iter().map(|m| m.1(l).to_string()).collect();
            out.push_str(&format!("{seed},{name},{}\n", values.join(",")));
        }
    }
    out
}

fn pct(i: &Interval) -> String {
    format!(
        "{:+.0}% [{:+.0}%, {:+.0}%]",
        100.0 * i.mid,
        100.0 * i.lo,
        100.0 * i.hi
    )
}

fn column(rows: &[Row], arm: usize, f: fn(&Life) -> f64) -> Vec<f64> {
    rows.iter().map(|r| f(&r.1[arm])).collect()
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn report(rows: &[Row]) -> Result<(), Error> {
    let change = |m: &Measure| Interval::change(&column(rows, 0, m.1), &column(rows, 1, m.1));
    let (a, b, c, d) = (&MEASURES[0], &MEASURES[1], &MEASURES[2], &MEASURES[3]);
    let i = change(a)?;
    println!("(4) first-visit loss {}: {}", pct(&i), i.at_most(-0.03));
    let i = change(b)?;
    println!("(1) bush sleeps {}: {}", pct(&i), i.at_most(0.05));
    let i = change(c)?;
    println!("(1) bush meals {}: {}", pct(&i), i.at_least(-0.05));
    let i = change(d)?;
    println!("(3) barren sleeps {}: {}", pct(&i), i.at_most(0.10));
    let i = change(&MEASURES[5])?;
    println!("(3) raised sleeps {}: {}", pct(&i), i.at_most(0.10));
    let wrong = |arm: usize| -> Vec<f64> { column(rows, arm, |l| f64::from(l.home.0)) };
    let diff: Vec<f64> = wrong(1).iter().zip(wrong(0)).map(|(p, n)| p - n).collect();
    let i = Interval::mean(&diff)?;
    println!(
        "(2) home wrong per test, raw P-N {:+.3} [{:+.3}, {:+.3}]: {}",
        i.mid,
        i.lo,
        i.hi,
        i.at_most(0.25)
    );
    let late = |arm: usize| -> Vec<f64> { column(rows, arm, |l| f64::from(l.home.1)) };
    let diff: Vec<f64> = late(1).iter().zip(late(0)).map(|(p, n)| p - n).collect();
    let i = Interval::mean(&diff)?;
    println!(
        "(6) forgetting: home wrong at 300 steps, raw P-N {:+.3} [{:+.3}, {:+.3}]: {}",
        i.mid,
        i.lo,
        i.hi,
        i.at_most(0.25)
    );
    println!("Means ({}):", NAMES.join(", "));
    for (name, m) in MEASURES {
        let means: Vec<String> = (0..NAMES.len())
            .map(|s| format!("{:.3}", mean(&column(rows, s, m))))
            .collect();
        println!("   {name}: {}", means.join(", "));
    }
    Ok(())
}

/// Mark 6 (D181): steps of a bush life, and where its world changes.
const LIFE_STEPS: usize = 6_000;
const CHANGE_AT: usize = LIFE_STEPS / 2;

#[derive(Clone, Copy, PartialEq)]
enum Shift {
    Food,
    Walls,
}

/// Meals per 1,000 steps after the world changes, in a bush life.
fn meals_after(setting: Setting, shift: Shift, seed: u64) -> Result<f64, String> {
    let mut mind: Learner = setting.mind(seed);
    let mut t = 0;
    let mut meals = 0;
    life::live_tuned(
        &mut mind,
        life::bushes(),
        seed,
        LIFE_STEPS,
        &[CHANGE_AT],
        |_, _, sim| match shift {
            Shift::Food => {
                sim.move_food();
            }
            Shift::Walls => {
                sim.move_walls(sim.grid().positions_of(apprentice::world::Cell::Wall).len() / 2);
            }
        },
        |_, _, o, _| {
            t += 1;
            meals += u32::from(t > CHANGE_AT && o.event == Event::Ate);
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(f64::from(meals) * 1000.0 / (LIFE_STEPS - CHANGE_AT) as f64)
}

/// Meals in the first 1,000 steps of the unseen world, raised (E).
fn carried(setting: Setting, seed: u64) -> Result<f64, String> {
    let plan = Plan::baseline();
    let (mut mind, _) = carry::raise(&plan, setting, seed).map_err(|e| e.to_string())?;
    let seen = carry::unseen(&plan, &mut mind, seed).map_err(|e| e.to_string())?;
    Ok(f64::from(seen.meals_first_1k))
}

type Reads = [f64; 3];

fn reads(setting: Setting, seed: u64) -> Result<Reads, String> {
    Ok([
        meals_after(setting, Shift::Food, seed)?,
        meals_after(setting, Shift::Walls, seed)?,
        carried(setting, seed)?,
    ])
}

fn long_run(args: &Args) -> Result<(), Error> {
    let n = Setting::from(Recall::default());
    let p = Setting::from(Recall {
        clone_prior: Some(args.prior),
        ..Recall::default()
    });
    let rows: Vec<Result<(Reads, Reads), String>> = std::thread::scope(|s| {
        let workers = std::thread::available_parallelism().map_or(1, |k| k.get());
        let chunks: Vec<_> = args
            .seeds
            .chunks(args.seeds.len().div_ceil(workers).max(1))
            .collect();
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|c| {
                s.spawn(move || {
                    c.iter()
                        .map(|&seed| Ok((reads(n, seed)?, reads(p, seed)?)))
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
    let rows = rows.into_iter().collect::<Result<Vec<_>, _>>()?;
    let names = [
        "after food moves: meals/1k",
        "after walls move: meals/1k",
        "carry E: meals first 1k",
    ];
    let mut worst = Verdict::Met;
    for (i, name) in names.iter().enumerate() {
        let base: Vec<f64> = rows.iter().map(|r| r.0[i]).collect();
        let test: Vec<f64> = rows.iter().map(|r| r.1[i]).collect();
        let c = Interval::change(&base, &test)?;
        let v = c.at_least(-0.05);
        println!(
            "(6) {name} {}: {v}  (means N {:.2}, P {:.2})",
            pct(&c),
            mean(&base),
            mean(&test)
        );
        worst = match (worst, v) {
            (Verdict::Missed, _) | (_, Verdict::Missed) => Verdict::Missed,
            (Verdict::Unclear, _) | (_, Verdict::Unclear) => Verdict::Unclear,
            _ => Verdict::Met,
        };
    }
    println!("(6) overall: {worst}");
    Ok(())
}

fn execute(args: &Args) -> Result<(), Error> {
    if args.long {
        return long_run(args);
    }
    let n = Recall::default();
    let p = Recall {
        clone_prior: Some(args.prior),
        ..n
    };
    let rows = lives_under(&args.seeds, &[n, p])?;
    report(&rows)?;
    fs::create_dir_all(&args.out)?;
    fs::write(args.out.join("hippo_prior.csv"), csv(&rows))?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse(&args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = execute(&args) {
        eprintln!("hippo_prior: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
