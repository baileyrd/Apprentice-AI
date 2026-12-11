//! The hippocampus's forecast as the map's prior for unseen squares (card
//! #1185 step 2, D181): each seed is lived twice, N with today's belief and
//! P with the clone forecast blended in (the hippocampus is wired in
//! whenever it is on). Rules are in docs/hippo/README.md § Step 2.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use apprentice::carry::{self, Plan};
use apprentice::judge::{Interval, Verdict, seed_list};
use apprentice::life::{self, Learner, Life, Measure, Setting, lives_under};
use apprentice::memory::{ClonePrior, Recall};
use apprentice::sim::Event;
use apprentice::world::Cell;

const USAGE: &str = "\
usage: hippo_prior [--long] [--seeds N] [--from SEED | --list A,B-C]
                   [--weight W] [--floor C] [--out DIR] | --merge DIR

Lives each seed twice (N today's belief, P clone forecast as prior for unseen
squares), writes DIR/hippo_prior.csv (default runs/hippo_prior) and prints
each mark's paired change with its 90% interval. --long also reads mark 6's
adaptation and carry (meals after a mid-life change, food moved or half the
walls moved; the raised apprentice's first 1,000 unseen steps). --merge DIR
reads every shard-*/hippo_prior.csv under DIR together. Defaults: seeds
101..110 (spent tuning seeds), weight 0.5, floor 0. Judging seeds 4701-4900
are Nano's OK'd block (D180), spent once the judge run starts.";

type Error = Box<dyn std::error::Error>;

struct Args {
    seeds: Vec<u64>,
    prior: ClonePrior,
    out: PathBuf,
    long: bool,
    merge: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let (mut count, mut from, mut list) = (10, 101, None);
    let mut prior = ClonePrior {
        weight: 0.5,
        floor: 0.0,
    };
    let (mut out, mut long, mut merge) = (PathBuf::from("runs/hippo_prior"), false, None);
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
            "--list" => list = Some(seed_list(value)?),
            "--weight" => prior.weight = value.parse().map_err(|_| bad())?,
            "--floor" => prior.floor = value.parse().map_err(|_| bad())?,
            "--out" => out = PathBuf::from(value),
            "--merge" => merge = Some(PathBuf::from(value)),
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
        merge,
    })
}

/// A count over the bush test world (`BUSH_STEPS`) per 1,000 steps (mark 1).
fn per_1k(count: u32) -> f64 {
    f64::from(count) * 1000.0 / life::BUSH_STEPS as f64
}

/// Per-seed measures of a shared life, in CSV column order. First-visit loss
/// is per first sighting, in nats, over the bush test world.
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
/// Mark 6's long-run reads, after the shared-life columns.
const LONG: [&str; 3] = ["food_meals_1k", "walls_meals_1k", "carry_meals_first_1k"];

/// One seed's arm: a value per column.
type Arm = Vec<f64>;
/// One seed: N then P.
type Row = (u64, [Arm; 2]);

const LIFE_STEPS: usize = 6_000;
const CHANGE_AT: usize = LIFE_STEPS / 2;

/// Meals per 1,000 steps after the world changes, in a bush life.
fn meals_after(setting: Setting, food: bool, seed: u64) -> Result<f64, String> {
    let mut mind: Learner = setting.mind(seed);
    let (mut t, mut meals) = (0, 0u32);
    life::live_tuned(
        &mut mind,
        life::bushes(),
        seed,
        LIFE_STEPS,
        &[CHANGE_AT],
        |_, _, sim| {
            if food {
                sim.move_food();
            } else {
                sim.move_walls(sim.grid().positions_of(Cell::Wall).len() / 2);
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

/// Meals in the first 1,000 steps of the unseen world, raised (E, D114).
fn carried(setting: Setting, seed: u64) -> Result<f64, String> {
    let plan = Plan::baseline();
    let (mut mind, _) = carry::raise(&plan, setting, seed).map_err(|e| e.to_string())?;
    let seen = carry::unseen(&plan, &mut mind, seed).map_err(|e| e.to_string())?;
    Ok(f64::from(seen.meals_first_1k))
}

fn long_reads(setting: Setting, seed: u64) -> Result<Arm, String> {
    Ok(vec![
        meals_after(setting, true, seed)?,
        meals_after(setting, false, seed)?,
        carried(setting, seed)?,
    ])
}

/// Runs `one` over `seeds` on every core, in seed order.
fn spread<T: Send>(
    seeds: &[u64],
    one: impl Fn(u64) -> Result<T, String> + Sync,
) -> Result<Vec<T>, String> {
    let workers = std::thread::available_parallelism().map_or(1, |k| k.get());
    let chunk = seeds.len().div_ceil(workers).max(1);
    let one = &one;
    let parts: Vec<Result<Vec<T>, String>> = std::thread::scope(|s| {
        let handles: Vec<_> = seeds
            .chunks(chunk)
            .map(|c| {
                s.spawn(move || {
                    c.iter()
                        .map(|&seed| one(seed))
                        .collect::<Result<Vec<T>, String>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err("a worker panicked".into())))
            .collect()
    });
    let mut all = Vec::new();
    for p in parts {
        all.extend(p?);
    }
    Ok(all)
}

fn names(long: bool) -> Vec<&'static str> {
    let mut n: Vec<&str> = MEASURES.iter().map(|m| m.0).collect();
    if long {
        n.extend(LONG);
    }
    n
}

fn run(args: &Args) -> Result<Vec<Row>, Error> {
    let n = Recall::default();
    let p = Recall {
        clone_prior: Some(args.prior),
        ..n
    };
    let rows = lives_under(&args.seeds, &[n, p])?;
    let mut table: Vec<Row> = rows
        .iter()
        .map(|(seed, lives)| {
            let arm = |l: &Life| MEASURES.iter().map(|m| m.1(l)).collect();
            (*seed, [arm(&lives[0]), arm(&lives[1])])
        })
        .collect();
    if args.long {
        let (sn, sp) = (Setting::from(n), Setting::from(p));
        let extra = spread(&args.seeds, |seed| {
            Ok((long_reads(sn, seed)?, long_reads(sp, seed)?))
        })?;
        for (row, (en, ep)) in table.iter_mut().zip(extra) {
            row.1[0].extend(en);
            row.1[1].extend(ep);
        }
    }
    Ok(table)
}

fn csv(cols: &[&str], rows: &[Row]) -> String {
    let mut out = format!("seed,setting,{}\n", cols.join(","));
    for (seed, arms) in rows {
        for (name, arm) in ["N", "P"].iter().zip(arms) {
            let v: Vec<String> = arm.iter().map(f64::to_string).collect();
            out.push_str(&format!("{seed},{name},{}\n", v.join(",")));
        }
    }
    out
}

/// Reads `hippo_prior.csv` text back; refuses a repeated seed.
fn read(text: &str, rows: &mut Vec<Row>, cols: &mut Vec<String>) -> Result<(), String> {
    let mut lines = text.lines();
    let head: Vec<String> = lines
        .next()
        .ok_or("empty csv")?
        .split(',')
        .skip(2)
        .map(str::to_string)
        .collect();
    if cols.is_empty() {
        *cols = head.clone();
    } else if *cols != head {
        return Err("shards disagree on columns".into());
    }
    let mut pending: Option<(u64, Arm)> = None;
    for line in lines {
        let mut f = line.split(',');
        let seed: u64 = f.next().ok_or("no seed")?.parse().map_err(|_| "bad seed")?;
        let arm = f.next().ok_or("no arm")?;
        let v: Arm = f
            .map(|x| x.parse().map_err(|_| "bad number"))
            .collect::<Result<_, _>>()?;
        match (arm, pending.take()) {
            ("N", None) => pending = Some((seed, v)),
            ("P", Some((s, n))) if s == seed => {
                if rows.iter().any(|r| r.0 == seed) {
                    return Err(format!("seed {seed} repeated"));
                }
                rows.push((seed, [n, v]));
            }
            _ => return Err(format!("unpaired line for seed {seed}")),
        }
    }
    Ok(())
}

fn merge(dir: &Path) -> Result<(Vec<String>, Vec<Row>), Error> {
    let mut shards: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| e.path().join("hippo_prior.csv"))
        .filter(|p| p.exists())
        .collect();
    shards.sort();
    let (mut rows, mut cols) = (Vec::new(), Vec::new());
    for s in &shards {
        read(&fs::read_to_string(s)?, &mut rows, &mut cols)?;
    }
    rows.sort_by_key(|r| r.0);
    Ok((cols, rows))
}

fn pct(i: &Interval) -> String {
    format!(
        "{:+.0}% [{:+.0}%, {:+.0}%]",
        100.0 * i.mid,
        100.0 * i.lo,
        100.0 * i.hi
    )
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn report(cols: &[String], rows: &[Row]) -> Result<(), Error> {
    let col = |name: &str, arm: usize| -> Option<Vec<f64>> {
        let i = cols.iter().position(|c| c == name)?;
        Some(rows.iter().map(|r| r.1[arm][i]).collect())
    };
    let change = |name: &str| -> Result<Option<Interval>, Error> {
        match (col(name, 0), col(name, 1)) {
            (Some(n), Some(p)) => Ok(Some(Interval::change(&n, &p)?)),
            _ => Ok(None),
        }
    };
    let raw = |name: &str| -> Result<Option<Interval>, Error> {
        match (col(name, 0), col(name, 1)) {
            (Some(n), Some(p)) => {
                let d: Vec<f64> = p.iter().zip(&n).map(|(p, n)| p - n).collect();
                Ok(Some(Interval::mean(&d)?))
            }
            _ => Ok(None),
        }
    };
    println!("{} seeds.", rows.len());
    let marks: [(&str, &str, bool, f64); 8] = [
        ("(4) first-visit loss", "first_loss", false, -0.03),
        ("(1) bush sleeps", "bush_sleeps_1k", false, 0.05),
        ("(1) bush meals", "bush_meals_1k", true, -0.05),
        ("(3) barren sleeps", "barren_sleeps", false, 0.10),
        ("(3) raised sleeps", "raised_sleeps", false, 0.10),
        (
            "(6) after food moves, meals/1k",
            "food_meals_1k",
            true,
            -0.05,
        ),
        (
            "(6) after walls move, meals/1k",
            "walls_meals_1k",
            true,
            -0.05,
        ),
        (
            "(6) carry E, meals first 1k",
            "carry_meals_first_1k",
            true,
            -0.05,
        ),
    ];
    for (label, name, at_least, bar) in marks {
        let Some(i) = change(name)? else { continue };
        let v: Verdict = if at_least {
            i.at_least(bar)
        } else {
            i.at_most(bar)
        };
        println!("{label} {}: {v}", pct(&i));
    }
    for (label, name) in [
        ("(2) home wrong per test, raw P-N", "home_wrong_100"),
        (
            "(6) forgetting: home wrong at 300 steps, raw P-N",
            "home_wrong_300",
        ),
    ] {
        if let Some(i) = raw(name)? {
            println!(
                "{label} {:+.3} [{:+.3}, {:+.3}]: {}",
                i.mid,
                i.lo,
                i.hi,
                i.at_most(0.25)
            );
        }
    }
    println!("Means (N, P):");
    for (i, c) in cols.iter().enumerate() {
        let m = |arm: usize| mean(&rows.iter().map(|r| r.1[arm][i]).collect::<Vec<_>>());
        println!("   {c}: {:.3}, {:.3}", m(0), m(1));
    }
    Ok(())
}

fn execute(args: &Args) -> Result<(), Error> {
    if let Some(dir) = &args.merge {
        let (cols, rows) = merge(dir)?;
        return report(&cols, &rows);
    }
    let rows = run(args)?;
    let cols: Vec<String> = names(args.long).iter().map(|s| s.to_string()).collect();
    report(&cols, &rows)?;
    fs::create_dir_all(&args.out)?;
    let refs = names(args.long);
    fs::write(args.out.join("hippo_prior.csv"), csv(&refs, &rows))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_csv_reads_back_and_refuses_a_repeated_seed() {
        let rows: Vec<Row> = vec![(1, [vec![1.0, 2.0], vec![3.0, 4.0]])];
        let text = csv(&["a", "b"], &rows);
        let (mut got, mut cols) = (Vec::new(), Vec::new());
        read(&text, &mut got, &mut cols).expect("reads");
        assert_eq!(
            (got.clone(), cols.clone()),
            (rows, vec!["a".into(), "b".into()])
        );
        assert!(read(&text, &mut got, &mut cols).is_err(), "seed 1 twice");
    }
}
