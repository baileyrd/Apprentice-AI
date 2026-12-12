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
use apprentice::memory::{ClonePrior, Recall, Traffic};
use apprentice::relearn;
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
const LONG: [&str; 7] = [
    "food_meals_1k",
    "food_first_loss",
    "walls_meals_1k",
    "walls_first_loss",
    "carry_e_meals",
    "carry_n_meals",
    "relearn_savings",
];

/// One seed's arm: a value per column.
type Arm = Vec<f64>;
/// One seed: N then P.
type Row = (u64, [Arm; 2]);

const LIFE_STEPS: usize = 6_000;
const CHANGE_AT: usize = LIFE_STEPS / 2;

/// After a mid-life change in a bush life: meals per 1,000 steps and loss
/// per first sighting since the change (D185 (a), the D92 changes).
fn adapted(setting: Setting, food: bool, seed: u64) -> Result<[f64; 2], String> {
    let mut mind: Learner = setting.mind(seed);
    let (mut t, mut meals) = (0, 0u32);
    let mut at_change = Traffic::default();
    life::live_tuned(
        &mut mind,
        life::bushes(),
        seed,
        LIFE_STEPS,
        &[CHANGE_AT],
        |_, m, sim| {
            at_change = m.model().traffic();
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
    let end = mind.model().traffic();
    let firsts = (end.firsts - at_change.firsts).max(1) as f64;
    let loss = (end.first_loss_milli - at_change.first_loss_milli) as f64 / 1000.0 / firsts;
    Ok([
        f64::from(meals) * 1000.0 / (LIFE_STEPS - CHANGE_AT) as f64,
        loss,
    ])
}

/// Meals in the first 1,000 steps of D114's unseen world: raised (E) and
/// newborn (N).
fn carried(setting: Setting, seed: u64) -> Result<[f64; 2], String> {
    let plan = Plan::baseline();
    let (mut raised, _) = carry::raise(&plan, setting, seed).map_err(|e| e.to_string())?;
    let e = carry::unseen(&plan, &mut raised, seed).map_err(|e| e.to_string())?;
    let n = carry::unseen(&plan, &mut setting.mind(seed), seed).map_err(|e| e.to_string())?;
    Ok([f64::from(e.meals_first_1k), f64::from(n.meals_first_1k)])
}

/// A/B/A relearn savings (D185 (c)); `NaN` where undefined.
fn savings(setting: Setting, seed: u64) -> Result<f64, String> {
    let setup = relearn::Setup {
        config: life::bushes(),
        seed,
        phase: 3_000,
    };
    let trace = relearn::run(&setup, &mut setting.mind(seed)).map_err(|e| e.to_string())?;
    Ok(relearn::learning(&trace).savings().unwrap_or(f64::NAN))
}

fn long_reads(setting: Setting, seed: u64) -> Result<Arm, String> {
    let (f, w) = (
        adapted(setting, true, seed)?,
        adapted(setting, false, seed)?,
    );
    let c = carried(setting, seed)?;
    Ok(vec![
        f[0],
        f[1],
        w[0],
        w[1],
        c[0],
        c[1],
        savings(setting, seed)?,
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
    let n = Recall {
        clone_prior: None,
        ..Recall::default()
    };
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
    let pair = |name: &str| Some((col(name, 0)?, col(name, 1)?));
    let change = |name: &str| -> Result<Option<Interval>, Error> {
        match pair(name) {
            Some((n, p)) => Ok(Some(Interval::change(&n, &p)?)),
            None => Ok(None),
        }
    };
    // Raw P-N on the seeds where both arms have a value, and how many were dropped.
    let raw = |name: &str| -> Result<Option<(Interval, usize)>, Error> {
        let Some((n, p)) = pair(name) else {
            return Ok(None);
        };
        let d: Vec<f64> = p
            .iter()
            .zip(&n)
            .map(|(p, n)| p - n)
            .filter(|x| x.is_finite())
            .collect();
        Ok(Some((Interval::mean(&d)?, rows.len() - d.len())))
    };
    println!("{} seeds.", rows.len());
    let marks: [(&str, &str, bool, f64); 9] = [
        ("(4) first-visit loss", "first_loss", false, -0.03),
        ("(1) bush sleeps", "bush_sleeps_1k", false, 0.05),
        ("(1) bush meals", "bush_meals_1k", true, -0.05),
        ("(3) barren sleeps", "barren_sleeps", false, 0.10),
        ("(3) raised sleeps", "raised_sleeps", false, 0.10),
        (
            "(6a) after food moves, meals/1k",
            "food_meals_1k",
            true,
            -0.05,
        ),
        (
            "(6a) after food moves, first-visit loss",
            "food_first_loss",
            false,
            0.05,
        ),
        (
            "(6a) after walls move, meals/1k",
            "walls_meals_1k",
            true,
            -0.05,
        ),
        (
            "(6a) after walls move, first-visit loss",
            "walls_first_loss",
            false,
            0.05,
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
    carry_mark(rows, cols)?;
    if let Some((i, dropped)) = raw("relearn_savings")? {
        println!(
            "(6c) forgetting: A/B/A relearn savings, raw P-N {:+.3} [{:+.3}, {:+.3}] ({dropped} seeds dropped, savings undefined in an arm): {}",
            i.mid,
            i.lo,
            i.hi,
            savings_verdict(&i)
        );
    }
    if let Some((i, _)) = raw("home_wrong_100")? {
        println!(
            "(2) home wrong per test, raw P-N {:+.3} [{:+.3}, {:+.3}]: {}",
            i.mid,
            i.lo,
            i.hi,
            i.at_most(0.25)
        );
    }
    if let Some((i, _)) = raw("home_wrong_300")? {
        println!(
            "(reported) home wrong at 300 steps, raw P-N {:+.3} [{:+.3}, {:+.3}]",
            i.mid, i.lo, i.hi
        );
    }
    println!("Means (N, P):");
    for (i, c) in cols.iter().enumerate() {
        let m = |arm: usize| {
            let v: Vec<f64> = rows
                .iter()
                .map(|r| r.1[arm][i])
                .filter(|x| x.is_finite())
                .collect();
            mean(&v)
        };
        println!("   {c}: {:.3}, {:.3}", m(0), m(1));
    }
    Ok(())
}

/// Mark 6b (D185): the experience effect, r = (E+1)/(N+1) per seed, must not
/// shrink under the prior: paired change r_P / r_N >= -5% (lower end). E_P
/// vs E_N and N_P vs N_N are reported beside it, unmarked.
fn carry_mark(rows: &[Row], cols: &[String]) -> Result<(), Error> {
    let at = |name: &str| cols.iter().position(|c| c == name);
    let (Some(e), Some(n)) = (at("carry_e_meals"), at("carry_n_meals")) else {
        return Ok(());
    };
    let logs: Vec<f64> = rows
        .iter()
        .map(|r| {
            let ratio = |arm: usize| (r.1[arm][e] + 1.0) / (r.1[arm][n] + 1.0);
            (ratio(1) / ratio(0)).ln()
        })
        .collect();
    let l = Interval::mean(&logs)?;
    let back = |x: f64| x.exp() - 1.0;
    let i = Interval {
        lo: back(l.lo),
        mid: back(l.mid),
        hi: back(l.hi),
    };
    println!(
        "(6b) carry: E-over-N meals ratio, P vs N {}: {}",
        pct(&i),
        i.at_least(-0.05)
    );
    for (label, k) in [("E", e), ("N", n)] {
        let col = |arm: usize| rows.iter().map(|r| r.1[arm][k]).collect::<Vec<f64>>();
        let c = Interval::change(&col(0), &col(1))?;
        println!("     (reported) {label} meals first 1k, P vs N {}", pct(&c));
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

/// Mark 6c. `relearn::Learning::savings` is second-A time over first-A time, so
/// LOWER is better: forgetting shows as P-N above +0.05 (upper end), not below.
fn savings_verdict(raw_p_minus_n: &Interval) -> Verdict {
    raw_p_minus_n.at_most(0.05)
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

    #[test]
    fn a_synthetic_table_reports_every_mark_6_read() {
        let cols: Vec<String> = ["carry_e_meals", "carry_n_meals", "relearn_savings"]
            .map(String::from)
            .to_vec();
        let rows: Vec<Row> = (0..6)
            .map(|s| {
                let x = s as f64;
                let nan = if s == 0 { f64::NAN } else { 0.5 };
                (s, [vec![10.0 + x, 5.0, 0.5], vec![10.0 + x, 5.0, nan]])
            })
            .collect();
        report(&cols, &rows).expect("reports");
        let text = csv(&["a", "b", "c"], &rows);
        let (mut got, mut got_cols) = (Vec::new(), Vec::new());
        read(&text, &mut got, &mut got_cols).expect("NaN reads back");
        assert!(got[0].1[1][2].is_nan());
    }

    #[test]
    fn relearn_ratio_is_lower_is_better() {
        let diffs = |v: f64| Interval::mean(&[v, v + 0.01, v - 0.01, v]).expect("interval");
        // P relearns slower than N (ratio up): forgetting, must not pass.
        assert_ne!(savings_verdict(&diffs(0.6)), Verdict::Met);
        // P relearns faster (ratio down): must pass.
        assert_eq!(savings_verdict(&diffs(-0.6)), Verdict::Met);
    }
}
