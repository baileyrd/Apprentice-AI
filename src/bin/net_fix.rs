//! Network-replay fix (docs/net-fix). Lives each seed as A (today's default:
//! the network learns every entry) and F (`Recall::fixed_net`), writes a CSV;
//! `--merge DIR` reads every `DIR/*/net_fix.csv` and prints the pinned marks.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use apprentice::judge::{Interval, seed_list};
use apprentice::life::{Life, Measure, lives_under};
use apprentice::memory::Recall;

const USAGE: &str = "usage: net_fix [--seeds LIST] [--out DIR] | --merge DIR --seeds LIST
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
/// A seed whose A and F rows are not both read yet.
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

/// The exact header every CSV must carry.
fn header() -> String {
    let names: Vec<&str> = MEASURES.iter().map(|m| m.0).collect();
    format!("seed,setting,{}", names.join(","))
}

/// Parses one CSV strictly: exact header, a known arm, finite metrics of the
/// right count. Returns (seed, is_f, metrics) lines.
fn parse_csv(text: &str) -> Result<Vec<(u64, bool, Vec<f64>)>, Error> {
    let mut lines = text.lines();
    if lines.next() != Some(header().as_str()) {
        return Err("bad or missing header".into());
    }
    lines
        .map(|line| {
            let mut it = line.split(',');
            let seed = it.next().ok_or("seed")?.parse::<u64>()?;
            let is_f = match it.next() {
                Some("A") => false,
                Some("F") => true,
                other => return Err(format!("unknown arm {other:?}: {line}").into()),
            };
            let v = it.map(str::parse).collect::<Result<Vec<f64>, _>>()?;
            if v.len() != MEASURES.len() || v.iter().any(|x| !x.is_finite()) {
                return Err(format!("bad metrics: {line}").into());
            }
            Ok((seed, is_f, v))
        })
        .collect()
}

/// Pairs parsed lines by seed. Requires exactly the `expected` seeds, each
/// with one A and one F; anything missing, repeated or extra is an error.
fn pair_rows(lines: Vec<(u64, bool, Vec<f64>)>, expected: &[u64]) -> Result<Vec<Row>, Error> {
    let mut want: Vec<u64> = expected.to_vec();
    want.sort_unstable();
    want.dedup();
    let mut rows: Vec<Half> = want.iter().map(|&s| (s, None, None)).collect();
    for (seed, is_f, v) in lines {
        let i = want
            .binary_search(&seed)
            .map_err(|_| format!("unexpected seed {seed}"))?;
        let cell = if is_f { &mut rows[i].2 } else { &mut rows[i].1 };
        if cell.replace(v).is_some() {
            return Err(format!("seed {seed} repeats an arm").into());
        }
    }
    rows.into_iter()
        .map(|(s, a, f)| {
            Ok((
                s,
                a.ok_or(format!("seed {s} lacks arm A"))?,
                f.ok_or(format!("seed {s} lacks arm F"))?,
            ))
        })
        .collect()
}

/// Reads every shard CSV one level under `dir` and pairs them against
/// exactly the `expected` seeds.
fn merge(dir: &Path, expected: &[u64]) -> Result<Vec<Row>, Error> {
    let mut lines = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path().join("net_fix.csv");
        if path.exists() {
            lines.extend(parse_csv(&fs::read_to_string(&path)?)?);
        }
    }
    pair_rows(lines, expected)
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
    let seeds = seed_list(&seeds)?;
    if let Some(dir) = merging {
        return report(&merge(&dir, &seeds)?);
    }
    let rows = live(&seeds)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn line(seed: u64, arm: &str) -> String {
        let v = vec!["1"; MEASURES.len()].join(",");
        format!("{seed},{arm},{v}")
    }

    fn text(lines: &[String]) -> String {
        format!("{}\n{}\n", header(), lines.join("\n"))
    }

    #[test]
    fn a_complete_exact_set_pairs() {
        let t = text(&[line(2, "F"), line(1, "A"), line(1, "F"), line(2, "A")]);
        let rows = pair_rows(parse_csv(&t).unwrap_or_default(), &[1, 2]);
        assert_eq!(rows.map(|r| r.len()).ok(), Some(2));
    }

    #[test]
    fn strictness_rejects_every_deviation() {
        let ok = [line(1, "A"), line(1, "F")];
        let bad_header = format!("seed,arm\n{}\n", ok.join("\n"));
        assert!(parse_csv(&bad_header).is_err());
        assert!(parse_csv("").is_err());
        assert!(parse_csv(&text(&[line(1, "X")])).is_err());
        assert!(
            parse_csv(&text(&[format!(
                "1,A,{}",
                "NaN,".repeat(MEASURES.len() - 1) + "1"
            )]))
            .is_err()
        );
        assert!(
            parse_csv(&text(&[format!(
                "1,A,{}",
                "inf,".repeat(MEASURES.len() - 1) + "1"
            )]))
            .is_err()
        );
        assert!(parse_csv(&text(&["1,A,1,2".to_string()])).is_err());
        let pair = |t: String, want: &[u64]| pair_rows(parse_csv(&t).unwrap_or_default(), want);
        assert!(pair(text(&ok), &[1, 2]).is_err(), "missing seed");
        assert!(pair(text(&ok), &[]).is_err(), "unexpected seed");
        assert!(pair(text(&[line(1, "A")]), &[1]).is_err(), "missing arm");
        assert!(
            pair(text(&[line(1, "A"), line(1, "A"), line(1, "F")]), &[1]).is_err(),
            "repeat"
        );
    }
}
