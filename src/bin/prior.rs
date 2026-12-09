//! The completion net as the map's prior (card #1189, D161-D163): each seed
//! is lived twice in the shared life of `apprentice::life`, N with today's
//! global prior and P with the completion net on. Rules are in
//! docs/network/README.md § Prior.

use std::fs;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::completion::CompletionNet;
use apprentice::judge::Interval;
use apprentice::life::{Life, Measure, lives_under};
use apprentice::memory::Recall;

const USAGE: &str = "\
usage: prior [--seeds N] [--from SEED | --list A,B-C] [--rate X] [--hidden N] [--out DIR]

Lives each seed twice (N global prior, P completion net) and prints each
mark's paired change with its 90% interval. Defaults: seeds 101..110 (spent
tuning seeds), rate 0.03, hidden 16. Writes DIR/prior.csv (default
runs/prior). Judging seeds need Nano's OK (D163).";

type Error = Box<dyn std::error::Error>;

struct Args {
    seeds: Vec<u64>,
    net: CompletionNet,
    out: PathBuf,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let (mut count, mut from, mut list) = (10, 101, None);
    let mut net = CompletionNet::default();
    let mut out = PathBuf::from("runs/prior");
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = || format!("bad {flag}: {value}");
        match flag.as_str() {
            "--seeds" => count = value.parse().map_err(|_| bad())?,
            "--from" => from = value.parse().map_err(|_| bad())?,
            "--list" => list = Some(apprentice::judge::seed_list(value)?),
            "--rate" => net.rate = value.parse().map_err(|_| bad())?,
            "--hidden" => {
                net.hidden = value
                    .parse::<usize>()
                    .ok()
                    .and_then(NonZeroUsize::new)
                    .ok_or_else(bad)?
            }
            "--out" => out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    if count == 0 {
        return Err("--seeds must be positive".into());
    }
    let seeds = list.unwrap_or_else(|| (from..from + count).collect());
    Ok(Args { seeds, net, out })
}

/// A count over the bush test world (`BUSH_STEPS`) per 1,000 steps, as D162 pins (b).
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
    println!("(a) first-visit loss {}: {}", pct(&i), i.at_most(-0.03));
    let i = change(b)?;
    println!("(b) bush sleeps {}: {}", pct(&i), i.at_most(0.10));
    let i = change(c)?;
    println!("(b) bush meals {}: {}", pct(&i), i.at_least(-0.10));
    let i = change(d)?;
    println!("(d) barren sleeps {}: {}", pct(&i), i.at_most(0.10));
    let i = change(&MEASURES[5])?;
    println!("(d) raised sleeps {}: {}", pct(&i), i.at_most(0.10));
    let wrong = |arm: usize| -> Vec<f64> { column(rows, arm, |l| f64::from(l.home.0)) };
    let diff: Vec<f64> = wrong(1).iter().zip(wrong(0)).map(|(p, n)| p - n).collect();
    let i = Interval::mean(&diff)?;
    println!(
        "(c) home wrong per test, raw P-N {:+.3} [{:+.3}, {:+.3}]: {}",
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

fn execute(args: &Args) -> Result<(), Error> {
    let n = Recall::default();
    let p = Recall {
        completion: Some(args.net),
        ..n
    };
    let rows = lives_under(&args.seeds, &[n, p])?;
    report(&rows)?;
    fs::create_dir_all(&args.out)?;
    fs::write(args.out.join("prior.csv"), csv(&rows))?;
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
        eprintln!("prior: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
