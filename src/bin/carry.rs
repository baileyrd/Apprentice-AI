//! The transfer harness (card #1219): what knowledge carries into a new
//! world. Raises each seed through four bush worlds, wipes one learned store
//! (or none, or all) and lives an unseen bush world; a newborn lives it too.
//! The design and how to read it are in docs/transfer/README.md.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::carry::{ARMS, Arm, Plan, Row, Unseen, rows};
use apprentice::judge::{Interval, seed_list};
use apprentice::life::Setting;
use apprentice::memory::Recall;

const USAGE: &str = "\
usage: carry [--seeds LIST] [--out DIR] [--report FILE]

Seeds as ranges, e.g. 1-200 (default 101-102, smoke). Lives the baseline
plan (four bush worlds of 1,000 steps, then an unseen bush world of 6,000)
seven ways: E experienced, P patterns wiped, M maps wiped, V own values
wiped, U mushroom wiped, F all four wiped, N newborn. Prints each measure
per arm against N and against E; writes DIR/carry.csv and
DIR/carry_raised.csv (default DIR: runs/carry). --report FILE prints the
report from a carry.csv already written, living no lives.";

type Error = Box<dyn std::error::Error>;

/// Parsed flags.
struct Args {
    seeds: Vec<u64>,
    out: PathBuf,
    /// Report from a `carry.csv` already written, living no lives.
    report: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut seeds = seed_list("101-102")?;
    let mut out = PathBuf::from("runs/carry");
    let mut report = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--seeds" => seeds = seed_list(value)?,
            "--out" => out = PathBuf::from(value),
            "--report" => report = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    if seeds.len() < 2 {
        return Err("--seeds needs at least 2 seeds for intervals".into());
    }
    Ok(Args { seeds, out, report })
}

/// Which way a measure is better.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Better {
    Higher,
    Lower,
}

/// A named per-seed measure of the unseen world.
struct Measure {
    name: &'static str,
    better: Better,
    of: fn(&Unseen) -> f64,
}

const MEASURES: [Measure; 7] = [
    Measure {
        name: "meals_first_1k",
        better: Better::Higher,
        of: |u| f64::from(u.meals_first_1k),
    },
    Measure {
        name: "settle_step",
        better: Better::Lower,
        of: |u| u.settle_step as f64,
    },
    Measure {
        name: "surprise_first_sight",
        better: Better::Lower,
        of: |u| u.surprise_first_sight,
    },
    Measure {
        name: "sleeps_first_1k",
        better: Better::Lower,
        of: |u| f64::from(u.sleeps_first_1k),
    },
    Measure {
        name: "sleeps_final_per_1k",
        better: Better::Lower,
        of: |u| u.sleeps_final_per_1k,
    },
    Measure {
        name: "sleeps",
        better: Better::Lower,
        of: |u| f64::from(u.sleeps),
    },
    Measure {
        name: "meals",
        better: Better::Higher,
        of: |u| f64::from(u.meals),
    },
];

fn at(arm: Arm) -> usize {
    ARMS.iter().position(|&a| a == arm).unwrap_or(0)
}

fn column(rows: &[Row], arm: Arm, f: fn(&Unseen) -> f64) -> Vec<f64> {
    rows.iter().map(|r| f(&r.arms[at(arm)])).collect()
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

const CSV_HEADER: &str = "seed,arm,meals_first_1k,settle_step,settled,surprise_first_sight,\
first_sights,sleeps_first_1k,sleeps_final_per_1k,sleeps,meals";

fn csv(rows: &[Row]) -> String {
    let mut out = format!("{CSV_HEADER}\n");
    for r in rows {
        for (arm, u) in ARMS.iter().zip(&r.arms) {
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{}\n",
                r.seed,
                arm.name(),
                u.meals_first_1k,
                u.settle_step,
                u8::from(u.settled),
                u.surprise_first_sight,
                u.first_sights,
                u.sleeps_first_1k,
                u.sleeps_final_per_1k,
                u.sleeps,
                u.meals
            ));
        }
    }
    out
}

fn raised_csv(rows: &[Row]) -> String {
    let mut out = String::from("seed,world,sleeps,meals\n");
    for r in rows {
        for (i, s) in r.raised.iter().enumerate() {
            out.push_str(&format!("{},{},{},{}\n", r.seed, i + 1, s.sleeps, s.meals));
        }
    }
    out
}

/// `x − base` paired: typical change and raw difference, as text.
fn versus(base: &[f64], xs: &[f64]) -> Result<(String, Interval), Error> {
    let change = Interval::change(base, xs)?;
    let diffs: Vec<f64> = xs.iter().zip(base).map(|(x, b)| x - b).collect();
    let raw = Interval::mean(&diffs)?;
    let text = format!(
        "{:+.0}% [{:+.0}%, {:+.0}%], raw {:+.2} [{:+.2}, {:+.2}]",
        100.0 * change.mid,
        100.0 * change.lo,
        100.0 * change.hi,
        raw.mid,
        raw.lo,
        raw.hi
    );
    Ok((text, raw))
}

/// Whether a raw-difference interval lies wholly on the better side of 0.
fn wholly_better(raw: Interval, better: Better) -> bool {
    match better {
        Better::Higher => raw.lo > 0.0,
        Better::Lower => raw.hi < 0.0,
    }
}

fn report(rows: &[Row], m: &Measure) -> Result<(), Error> {
    let newborn = column(rows, Arm::Newborn, m.of);
    let experienced = column(rows, Arm::Experienced, m.of);
    let (text, transfer) = versus(&newborn, &experienced)?;
    let transfers = wholly_better(transfer, m.better);
    let side = if m.better == Better::Higher {
        "higher"
    } else {
        "lower"
    };
    println!(
        "{} ({side} is better); E vs N {text}: {}",
        m.name,
        if transfers {
            "transfers"
        } else {
            "no transfer shown"
        }
    );
    let gap = mean(&newborn) - mean(&experienced);
    for &arm in &ARMS {
        let xs = column(rows, arm, m.of);
        let own = Interval::mean(&xs)?;
        let mut line = format!(
            "   {} {:.2} [{:.2}, {:.2}]",
            arm.name(),
            own.mid,
            own.lo,
            own.hi
        );
        if !matches!(arm, Arm::Experienced | Arm::Newborn) {
            let (vs_n, _) = versus(&newborn, &xs)?;
            let (vs_e, _) = versus(&experienced, &xs)?;
            let lost = if transfers {
                format!("{:.0}%", 100.0 * (mean(&xs) - mean(&experienced)) / gap)
            } else {
                "n/a".into()
            };
            line.push_str(&format!("; vs N {vs_n}; vs E {vs_e}; share lost {lost}"));
        }
        println!("{line}");
    }
    Ok(())
}

/// Rows from a `carry.csv`: one row per seed per arm, arms in [`ARMS`]
/// order. Upbringing worlds are not in it, so `raised` is empty.
fn from_csv(text: &str) -> Result<Vec<Row>, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("empty carry.csv")?;
    if header != CSV_HEADER {
        return Err(format!("unexpected carry.csv header: {header}"));
    }
    let lines: Vec<&str> = lines.filter(|l| !l.is_empty()).collect();
    if !lines.len().is_multiple_of(ARMS.len()) {
        return Err(format!(
            "{} rows is not whole seeds of {} arms",
            lines.len(),
            ARMS.len()
        ));
    }
    let rows: Vec<Row> = lines
        .chunks(ARMS.len())
        .map(|seed_rows| {
            let mut seed = None;
            let mut arms = Vec::with_capacity(ARMS.len());
            for (line, arm) in seed_rows.iter().zip(ARMS) {
                let (s, u) = unseen_from(line, arm)?;
                if seed.is_some_and(|first| first != s) {
                    return Err(format!("seed {s} breaks the arms of seed {seed:?}"));
                }
                seed = Some(s);
                arms.push(u);
            }
            Ok(Row {
                seed: seed.unwrap_or_default(),
                raised: Vec::new(),
                arms,
            })
        })
        .collect::<Result<_, String>>()?;
    let mut seen = HashSet::new();
    if let Some(r) = rows.iter().find(|r| !seen.insert(r.seed)) {
        return Err(format!(
            "seed {} appears more than once; seeds must be distinct to pair",
            r.seed
        ));
    }
    Ok(rows)
}

/// One CSV line: its seed and what the unseen world showed, checked to be
/// arm `arm`.
fn unseen_from(line: &str, arm: Arm) -> Result<(u64, Unseen), String> {
    let f: Vec<&str> = line.split(',').collect();
    if f.len() != 11 || f[1] != arm.name() {
        return Err(format!("expected 11 fields for arm {}: {line}", arm.name()));
    }
    let bad = |i: usize| format!("bad field {i} in: {line}");
    let int = |i: usize| f[i].parse::<u32>().map_err(|_| bad(i));
    let real = |i: usize| f[i].parse::<f64>().map_err(|_| bad(i));
    let seed = f[0].parse::<u64>().map_err(|_| bad(0))?;
    Ok((
        seed,
        Unseen {
            meals_first_1k: int(2)?,
            settle_step: f[3].parse().map_err(|_| bad(3))?,
            settled: int(4)? == 1,
            surprise_first_sight: real(5)?,
            first_sights: int(6)?,
            sleeps_first_1k: int(7)?,
            sleeps_final_per_1k: real(8)?,
            sleeps: int(9)?,
            meals: int(10)?,
        },
    ))
}

fn print_report(rows: &[Row]) -> Result<(), Error> {
    for m in &MEASURES {
        report(rows, m)?;
    }
    for arm in ARMS {
        let settled = rows.iter().filter(|r| r.arms[at(arm)].settled).count();
        let sights = mean(&column(rows, arm, |u| f64::from(u.first_sights)));
        println!(
            "{}: settled {settled}/{}, first sights {sights:.1}",
            arm.name(),
            rows.len()
        );
    }
    Ok(())
}

fn execute(args: &Args) -> Result<(), Error> {
    if let Some(path) = &args.report {
        let rows = from_csv(&fs::read_to_string(path)?)?;
        if rows.len() < 2 {
            return Err("the report needs at least 2 seeds".into());
        }
        println!(
            "carry: {} seeds from {} (reported from the file, no lives lived)",
            rows.len(),
            path.display()
        );
        return print_report(&rows);
    }
    let plan = Plan::baseline();
    let rows = rows(&plan, Setting::from(Recall::default()), &args.seeds)?;
    let first = args.seeds.first().copied().unwrap_or(0);
    let last = args.seeds.last().copied().unwrap_or(0);
    println!(
        "carry: {} seeds ({first}..{last}), unseen world {} steps",
        args.seeds.len(),
        plan.unseen_steps()
    );
    print_report(&rows)?;
    fs::create_dir_all(&args.out)?;
    fs::write(args.out.join("carry.csv"), csv(&rows))?;
    fs::write(args.out.join("carry_raised.csv"), raised_csv(&rows))?;
    Ok(())
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse(&raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match execute(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("carry: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_parse_as_ranges() {
        let a = parse(&["--seeds".into(), "1-3,7".into()]).unwrap();
        assert_eq!(a.seeds, vec![1, 2, 3, 7]);
    }

    #[test]
    fn csv_round_trips() {
        let u = |k: u32| Unseen {
            meals_first_1k: k,
            settle_step: 100 * k as usize,
            settled: k.is_multiple_of(2),
            surprise_first_sight: 0.1 + f64::from(k) / 7.0,
            first_sights: 190 + k,
            sleeps_first_1k: k + 1,
            sleeps_final_per_1k: f64::from(k) / 3.0,
            sleeps: 2 * k,
            meals: 40 + k,
        };
        let rows: Vec<Row> = (1..=2)
            .map(|seed| Row {
                seed,
                raised: Vec::new(),
                arms: (0..ARMS.len() as u32).map(|k| u(k + seed as u32)).collect(),
            })
            .collect();
        let back = from_csv(&csv(&rows)).unwrap();
        assert_eq!(back.len(), 2);
        for (a, b) in rows.iter().zip(&back) {
            assert_eq!(a.seed, b.seed);
            assert_eq!(a.arms, b.arms);
        }
    }

    /// A complete block of seven arms for `seed`, as CSV lines.
    fn block(seed: u64) -> String {
        ARMS.iter()
            .map(|a| format!("{seed},{},1,0,1,0.5,190,1,0,1,40\n", a.name()))
            .collect()
    }

    #[test]
    fn distinct_seeds_are_accepted() {
        let text = format!("{CSV_HEADER}\n{}{}", block(1), block(2));
        let rows = from_csv(&text).unwrap();
        assert_eq!(rows.iter().map(|r| r.seed).collect::<Vec<_>>(), vec![1, 2]);
    }

    #[test]
    fn a_seed_repeated_in_a_later_block_is_refused() {
        let text = format!("{CSV_HEADER}\n{}{}{}", block(1), block(2), block(1));
        let err = from_csv(&text).unwrap_err();
        assert!(err.contains("seed 1 appears more than once"), "{err}");
    }

    #[test]
    fn csv_with_arms_out_of_order_is_refused() {
        let text = format!("{CSV_HEADER}\n1,P,1,0,1,0.5,190,1,0,1,40\n");
        assert!(from_csv(&text).is_err());
    }

    #[test]
    fn one_seed_is_refused() {
        assert!(parse(&["--seeds".into(), "5".into()]).is_err());
    }

    #[test]
    fn better_side_follows_the_measure() {
        let up = Interval {
            lo: 0.5,
            mid: 1.0,
            hi: 1.5,
        };
        assert!(wholly_better(up, Better::Higher));
        assert!(!wholly_better(up, Better::Lower));
        let across = Interval {
            lo: -0.5,
            mid: 0.0,
            hi: 0.5,
        };
        assert!(!wholly_better(across, Better::Higher));
        assert!(!wholly_better(across, Better::Lower));
    }
}
