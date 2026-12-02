//! The cue-choice comparison for the reward-gated fast learner: tuning on
//! spent seeds, and judging the marks pinned in `docs/mushroom/README.md`.

use std::process::ExitCode;

use apprentice::judge::Interval;
use apprentice::mushroom::{Arm, Settings, Shape, Trial, overlap, run};

const USAGE: &str = "\
usage: mushroom --tune
       mushroom --judge [--from SEED] [--seeds N] [--units U] [--active K] [--fan-in F]
                        [--thr-a T] [--thr-b T] [--thr-c T] [--thr-o T]

--tune: seeds 201-210, prints mean separation for the mushroom over its grid
(units 500/2000/5000, active share 1%/5%, fan-in 2/3/4, each threshold) and
for each other arm over its thresholds, with the pick by the pinned rule.
--judge: judges the three marks on seeds FROM..FROM+N-1 (judge once on
1701, 200) at the settings given.";

const THRESHOLDS: [f64; 4] = [0.25, 0.5, 0.75, 0.9];
const TUNE: std::ops::Range<u64> = 201..211;

fn mean_sep(arm: Arm, set: Settings, seeds: std::ops::Range<u64>) -> f64 {
    let n = seeds.clone().count() as f64;
    seeds.map(|s| run(arm, set, s).separation).sum::<f64>() / n
}

fn shape(units: usize, share: f64, fan_in: usize) -> Shape {
    Shape {
        units,
        active: ((units as f64 * share).round() as usize).max(1),
        fan_in,
    }
}

fn tune() {
    let base = shape(500, 0.05, 3);
    println!("arm        picked threshold  mean S (201-210)");
    let mut picks = vec![];
    for arm in [Arm::Kind, Arm::Dense, Arm::Oracle] {
        let best = THRESHOLDS
            .iter()
            .map(|&t| {
                let set = Settings {
                    shape: base,
                    threshold: t,
                };
                (t, mean_sep(arm, set, TUNE))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.total_cmp(&a.0)))
            .unwrap_or((0.5, 0.0));
        println!("{arm:?}  {:.2}  {:.3}", best.0, best.1);
        picks.push((arm, best));
    }
    println!("mushroom grid: units active fan_in thr  mean S  overlap(R,L)  overlap(R,R)");
    let mut best: Option<(f64, usize, f64, usize, f64)> = None;
    for units in [500, 2000, 5000] {
        for share in [0.01, 0.05] {
            for fan_in in [2, 3, 4] {
                let sh = shape(units, share, fan_in);
                for &t in &THRESHOLDS {
                    let set = Settings {
                        shape: sh,
                        threshold: t,
                    };
                    let s = mean_sep(Arm::Mushroom, set, TUNE);
                    let (ol, or) = TUNE
                        .map(|seed| overlap(sh, seed))
                        .fold((0.0, 0.0), |a, x| (a.0 + x.0 / 10.0, a.1 + x.1 / 10.0));
                    println!(
                        "{units:>5} {:>5} {fan_in} {t:.2}  {s:.3}  {ol:.3}  {or:.3}",
                        sh.active
                    );
                    let better = best.is_none_or(|b| s > b.0 || (s == b.0 && units < b.1));
                    if better {
                        best = Some((s, units, share, fan_in, t));
                    }
                }
            }
        }
    }
    if let Some((s, units, share, fan_in, t)) = best {
        println!(
            "pick: units {units} active {} fan-in {fan_in} threshold {t:.2}  (mean S {s:.3})",
            shape(units, share, fan_in).active
        );
    }
}

struct Args {
    from: u64,
    seeds: u64,
    shape: Shape,
    thr: [f64; 4],
}

fn parse(args: impl Iterator<Item = String>) -> Result<Option<Args>, String> {
    let mut a = Args {
        from: 201,
        seeds: 10,
        shape: shape(500, 0.05, 3),
        thr: [0.5; 4],
    };
    let (mut tuning, mut judging) = (false, false);
    let mut it = args;
    while let Some(flag) = it.next() {
        let mut val = || it.next().ok_or(format!("{flag} needs a value"));
        let bad = |e: String| format!("{flag}: {e}");
        let int = |s: String| s.parse::<u64>().map_err(|e| bad(e.to_string()));
        let float = |s: String| s.parse::<f64>().map_err(|e| bad(e.to_string()));
        match flag.as_str() {
            "--tune" => tuning = true,
            "--judge" => judging = true,
            "--from" => a.from = int(val()?)?,
            "--seeds" => a.seeds = int(val()?)?,
            "--units" => a.shape.units = int(val()?)? as usize,
            "--active" => a.shape.active = int(val()?)? as usize,
            "--fan-in" => a.shape.fan_in = int(val()?)? as usize,
            "--thr-a" => a.thr[0] = float(val()?)?,
            "--thr-b" => a.thr[1] = float(val()?)?,
            "--thr-c" => a.thr[2] = float(val()?)?,
            "--thr-o" => a.thr[3] = float(val()?)?,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    if tuning {
        tune();
        return Ok(None);
    }
    if !judging {
        return Err("give --tune or --judge".into());
    }
    Ok(Some(a))
}

fn judge(a: &Args) -> Result<(), String> {
    let err = |e: apprentice::judge::JudgeError| e.to_string();
    let seeds = a.from..a.from + a.seeds;
    let arms = [Arm::Kind, Arm::Dense, Arm::Mushroom, Arm::Oracle];
    let thr = [a.thr[0], a.thr[1], a.thr[2], a.thr[3]];
    let trials: Vec<Vec<Trial>> = arms
        .iter()
        .zip(thr)
        .map(|(&arm, threshold)| {
            let set = Settings {
                shape: a.shape,
                threshold,
            };
            seeds.clone().map(|s| run(arm, set, s)).collect()
        })
        .collect();
    let sep = |i: usize| -> Vec<f64> { trials[i].iter().map(|t| t.separation).collect() };
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let (k, d, m, o) = (sep(0), sep(1), sep(2), sep(3));
    let one = Interval::mean(&m).map_err(err)?;
    println!(
        "1 mushroom separation S: {:.3} [{:.3}, {:.3}] (lower >= 0.60): {}",
        one.mid,
        one.lo,
        one.hi,
        one.at_least(0.60)
    );
    let diff = |a: &[f64], b: &[f64]| -> Vec<f64> { a.iter().zip(b).map(|(x, y)| x - y).collect() };
    let two = Interval::mean(&diff(&m, &k)).map_err(err)?;
    println!(
        "2 mushroom - kind rule: {:+.3} [{:+.3}, {:+.3}] (lower >= +0.40): {}; raw S {:.3} -> {:.3}",
        two.mid,
        two.lo,
        two.hi,
        two.at_least(0.40),
        mean(&k),
        mean(&m)
    );
    let three = Interval::mean(&diff(&m, &d)).map_err(err)?;
    println!(
        "3 mushroom - dense readout: {:+.3} [{:+.3}, {:+.3}] (lower >= +0.15): {}; raw S {:.3} -> {:.3}",
        three.mid,
        three.lo,
        three.hi,
        three.at_least(0.15),
        mean(&d),
        mean(&m)
    );
    println!(
        "reported: oracle S {:.3}; approach on R/L mushroom {:.3}/{:.3}",
        mean(&o),
        trials[2].iter().map(|t| t.on_r).sum::<f64>() / trials[2].len() as f64,
        trials[2].iter().map(|t| t.on_l).sum::<f64>() / trials[2].len() as f64
    );
    let (ol, or) = seeds
        .clone()
        .map(|s| overlap(a.shape, s))
        .fold((0.0, 0.0), |x, y| (x.0 + y.0, x.1 + y.1));
    let n = a.seeds as f64;
    println!(
        "reported: code overlap R-L {:.3}, R-R {:.3}",
        ol / n,
        or / n
    );
    Ok(())
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1)) {
        Ok(None) => ExitCode::SUCCESS,
        Ok(Some(a)) => match judge(&a) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}
