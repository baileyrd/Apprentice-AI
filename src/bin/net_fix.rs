//! Network-replay fix (docs/net-fix). Lives each seed as A (today's default:
//! the network learns every entry) and F (`Recall::fixed_net`), writes a CSV;
//! `--merge DIR` reads every `DIR/*/net_fix.csv` and prints the pinned marks.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use apprentice::judge::{Interval, seed_list};
use apprentice::life::{Life, Measure, lives_under};
use apprentice::memory::Recall;

const USAGE: &str = "usage: net_fix [--seeds LIST] [--out DIR] | --merge DIR
Default seeds 101-110 (spent tuning seeds), default DIR runs/net-fix.";

/// Home-test hard limit (D15): at most this many more wrong answers, raw.
const HOME_LIMIT: f64 = 0.25;

const MEASURES: [Measure; 8] = [
    ("bush_taught", |l| l.bush.traffic.taught as f64),
    ("bush_sleeps", |l| f64::from(l.bush.sleeps)),
    ("barren_sleeps", |l| f64::from(l.barren.sleeps)),
    ("home_wrong_100", |l| f64::from(l.home.0)),
    ("bush_meals", |l| f64::from(l.bush.meals)),
    ("barren_meals", |l| f64::from(l.barren.meals)),
    ("barren_hopes", |l| f64::from(l.barren.hopes)),
    ("raised_sleeps", |l| f64::from(l.raised.sleeps)),
];

type Error = Box<dyn std::error::Error>;
/// One seed's measures under A and under F.
type Row = (u64, Vec<f64>, Vec<f64>);
/// A seed whose A and F rows may not both be read yet.
type Half = (u64, Option<Vec<f64>>, Option<Vec<f64>>);

fn live(seeds: &[u64]) -> Result<Vec<Row>, Error> {
    let rows = lives_under(seeds, &[Recall::default(), Recall::fixed_net()])?;
    let take = |l: &Life| MEASURES.iter().map(|m| m.1(l)).collect();
    Ok(rows
        .iter()
        .map(|(s, l)| (*s, take(&l[0]), take(&l[1])))
        .collect())
}

fn csv(rows: &[Row]) -> String {
    let names: Vec<&str> = MEASURES.iter().map(|m| m.0).collect();
    let mut out = format!("seed,setting,{}\n", names.join(","));
    for (seed, a, f) in rows {
        for (name, v) in [("A", a), ("F", f)] {
            let v: Vec<String> = v.iter().map(f64::to_string).collect();
            out.push_str(&format!("{seed},{name},{}\n", v.join(",")));
        }
    }
    out
}

/// Reads shard CSVs one level under `dir`, paired by seed. Refuses repeats.
fn merge(dir: &Path) -> Result<Vec<Row>, Error> {
    let mut by_seed: Vec<Half> = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path().join("net_fix.csv");
        if !path.exists() {
            continue;
        }
        for line in fs::read_to_string(&path)?.lines().skip(1) {
            let mut it = line.split(',');
            let (seed, name) = (
                it.next().ok_or("seed")?.parse::<u64>()?,
                it.next().ok_or("setting")?,
            );
            let v = it.map(str::parse).collect::<Result<Vec<f64>, _>>()?;
            let at = by_seed.iter().position(|r| r.0 == seed);
            let slot = match at {
                Some(i) => &mut by_seed[i],
                None => {
                    by_seed.push((seed, None, None));
                    by_seed.last_mut().ok_or("row")?
                }
            };
            let cell = if name == "A" {
                &mut slot.1
            } else {
                &mut slot.2
            };
            if cell.replace(v).is_some() {
                return Err(format!("seed {seed} repeats setting {name}").into());
            }
        }
    }
    by_seed.sort_by_key(|r| r.0);
    by_seed
        .into_iter()
        .map(|(s, a, f)| Ok((s, a.ok_or("unpaired seed")?, f.ok_or("unpaired seed")?)))
        .collect()
}

fn report(rows: &[Row]) -> Result<(), Error> {
    let col = |side: usize, m: usize| -> Vec<f64> {
        rows.iter()
            .map(|r| if side == 0 { r.1[m] } else { r.2[m] })
            .collect()
    };
    let (a, f) = (0, 1);
    let typical = |m: usize| Interval::change(&col(a, m), &col(f, m));
    let pct = |i: &Interval| {
        format!(
            "{:+.0}% [{:+.0}%, {:+.0}%]",
            100.0 * i.mid,
            100.0 * i.lo,
            100.0 * i.hi
        )
    };
    println!(
        "{} seeds, F (fixed network replay) vs A (today's default), paired.",
        rows.len()
    );
    let i = typical(0)?;
    println!(
        "1. patterns taught (bush) {} <= -50%: {}",
        pct(&i),
        i.at_most(-0.5)
    );
    for (n, m) in [(2, 1), (3, 2)] {
        let i = typical(m)?;
        println!(
            "{n}. {} {} <= +10%: {}",
            MEASURES[m].0,
            pct(&i),
            i.at_most(0.1)
        );
    }
    let d: Vec<f64> = col(a, 3)
        .iter()
        .zip(col(f, 3))
        .map(|(x, y)| y - x)
        .collect();
    let i = Interval::mean(&d)?;
    println!(
        "4. home wrong@100 raw {:+.3} [{:+.3}, {:+.3}] upper <= {HOME_LIMIT}: {}",
        i.mid,
        i.lo,
        i.hi,
        i.at_most(HOME_LIMIT)
    );
    println!("Reported, not judged:");
    for (m, measure) in MEASURES.iter().enumerate().skip(4) {
        let (ma, mf) = (
            col(a, m).iter().sum::<f64>() / rows.len() as f64,
            col(f, m).iter().sum::<f64>() / rows.len() as f64,
        );
        println!(
            "   {} {ma:.1} -> {mf:.1}, typical {}",
            measure.0,
            pct(&typical(m)?)
        );
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), Error> {
    let (mut seeds, mut out, mut merging) =
        ("101-110".to_string(), PathBuf::from("runs/net-fix"), None);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--seeds" => seeds = value.clone(),
            "--out" => out = PathBuf::from(value),
            "--merge" => merging = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown flag: {flag}\n{USAGE}").into()),
        }
    }
    if let Some(dir) = merging {
        return report(&merge(&dir)?);
    }
    let rows = live(&seed_list(&seeds)?)?;
    fs::create_dir_all(&out)?;
    fs::write(out.join("net_fix.csv"), csv(&rows))?;
    report(&rows)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("net_fix: {e}");
            ExitCode::FAILURE
        }
    }
}
