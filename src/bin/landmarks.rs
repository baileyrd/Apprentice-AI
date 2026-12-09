//! Self-learned landmarks (card #511, D166-D169): does weighting squares that
//! never change more, when judging a map's fit, keep the home test, adaptation
//! and bush sleeps intact? Marks are in docs/recognition/README.md § Landmarks.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::carry::{Plan, Row, Unseen, rows};
use apprentice::judge::{Interval, seed_list};
use apprentice::life::{
    Answers, BUSH_STEPS, Life, Setting, home_test, home_trial, lives_under, trial_places,
};
use apprentice::memory::{Landmarks, Recall};

const USAGE: &str = "\
usage: landmarks [--seeds LIST] [--gain G] [--cap C] [--grid] [--out DIR]

Seeds as ranges (default 101-110, spent tuning seeds). Lives each seed with
landmarks off and on (gain G default 2, cap C default 8), paired. With --grid
runs the pinned tuning grid, gain 1,2,4 x cap 4,8,16, home test only (D169
picks by M1), and prints M1 for each.
Prints M1 home test wrong after 100 steps (raw), M2 carry arm E meals in the
first 1,000 steps, M3 bush meals and sleeps; writes DIR/landmarks.csv
(default DIR: runs/landmarks).";

type Error = Box<dyn std::error::Error>;

/// D15 hard limit: raw upper end of the paired home-test difference.
const HOME_LIMIT: f64 = 0.25;
/// D168 no-regression bar for M2 and M3.
const FLOOR: f64 = -0.05;
const GRID_GAIN: [f64; 3] = [1.0, 2.0, 4.0];
const GRID_CAP: [u32; 3] = [4, 8, 16];

struct Args {
    seeds: Vec<u64>,
    gain: f64,
    cap: u32,
    grid: bool,
    out: PathBuf,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut a = Args {
        seeds: seed_list("101-110")?,
        gain: 2.0,
        cap: 8,
        grid: false,
        out: PathBuf::from("runs/landmarks"),
    };
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if flag == "--grid" {
            a.grid = true;
            continue;
        }
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = || format!("bad {flag}: {value}");
        match flag.as_str() {
            "--seeds" => a.seeds = seed_list(value)?,
            "--gain" => a.gain = value.parse().map_err(|_| bad())?,
            "--cap" => a.cap = value.parse().map_err(|_| bad())?,
            "--out" => a.out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    if a.seeds.len() < 2 {
        return Err("--seeds needs at least 2 seeds for intervals".into());
    }
    if a.cap == 0 || a.gain < 0.0 {
        return Err("--cap must be positive and --gain not negative".into());
    }
    Ok(a)
}

/// One candidate's lives and carry rows next to the baseline's.
struct Run {
    off: Vec<Life>,
    on: Vec<Life>,
    carry_off: Vec<Row>,
    carry_on: Vec<Row>,
    /// Each seed's five home trials (home, changed home, three strangers).
    trials_off: Vec<Vec<Answers>>,
    trials_on: Vec<Vec<Answers>>,
}

/// One seed's home trials, answers kept per place (D168 reports the rules).
fn trials(setting: Setting, seed: u64) -> Result<Vec<Answers>, Box<dyn std::error::Error + Send>> {
    let one = |place| {
        let mut mind = setting.mind(seed);
        home_trial(&mut mind, place, seed)
            .map(|a| {
                a.unwrap_or(Answers {
                    asked: false,
                    last: false,
                })
            })
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send>)
    };
    trial_places().map(one).collect()
}

/// Home trials for every seed, one thread per seed.
fn all_trials(setting: Setting, seeds: &[u64]) -> Result<Vec<Vec<Answers>>, Error> {
    let out: Vec<_> = std::thread::scope(|s| {
        let hs: Vec<_> = seeds
            .iter()
            .map(|&seed| s.spawn(move || trials(setting, seed).map_err(|e| e.to_string())))
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap_or(Err("a worker panicked".into())))
            .collect()
    });
    Ok(out.into_iter().collect::<Result<_, _>>()?)
}

fn run(seeds: &[u64], landmarks: Landmarks) -> Result<Run, Error> {
    let off = Recall::default();
    let on = Recall {
        landmarks: Some(landmarks),
        ..off
    };
    let lives = lives_under(seeds, &[off, on])?;
    let plan = Plan::baseline();
    Ok(Run {
        off: lives.iter().map(|l| l.1[0]).collect(),
        on: lives.iter().map(|l| l.1[1]).collect(),
        carry_off: rows(&plan, Setting::from(off), seeds)?,
        carry_on: rows(&plan, Setting::from(on), seeds)?,
        trials_off: all_trials(Setting::from(off), seeds)?,
        trials_on: all_trials(Setting::from(on), seeds)?,
    })
}

fn pct(i: &Interval) -> String {
    format!(
        "{:+.1}% [{:+.1}%, {:+.1}%]",
        100.0 * i.mid,
        100.0 * i.lo,
        100.0 * i.hi
    )
}

fn column(lives: &[Life], f: fn(&Life) -> f64) -> Vec<f64> {
    lives.iter().map(f).collect()
}

/// Raw paired mean difference, on minus off.
fn raw(off: &[f64], on: &[f64]) -> Result<Interval, Error> {
    let d: Vec<f64> = off.iter().zip(on).map(|(b, t)| t - b).collect();
    Ok(Interval::mean(&d)?)
}

/// Prints the three marks; returns M1's raw interval.
fn report(r: &Run) -> Result<Interval, Error> {
    let w100 = |l: &Life| f64::from(l.home.0);
    let w300 = |l: &Life| f64::from(l.home.1);
    let m1 = raw(&column(&r.off, w100), &column(&r.on, w100))?;
    println!(
        "M1 home wrong@100 on-off raw {:+.3} [{:+.3}, {:+.3}], upper <= {HOME_LIMIT}: {}",
        m1.mid,
        m1.lo,
        m1.hi,
        m1.at_most(HOME_LIMIT)
    );
    let l300 = raw(&column(&r.off, w300), &column(&r.on, w300))?;
    println!(
        "   (reported) wrong@300 raw {:+.3} [{:+.3}, {:+.3}]; mean wrong@100 off {:.3} on {:.3}",
        l300.mid,
        l300.lo,
        l300.hi,
        mean(&column(&r.off, w100)),
        mean(&column(&r.on, w100))
    );
    let meals = |rows: &[Row]| -> Vec<f64> {
        rows.iter()
            .map(|row| f64::from(row.arms[0].meals_first_1k))
            .collect()
    };
    let (e_off, e_on) = (meals(&r.carry_off), meals(&r.carry_on));
    let m2 = Interval::change(&e_off, &e_on)?;
    println!(
        "M2 carry E meals first 1k {} (raw means {:.1} -> {:.1}), lower >= {FLOOR}: {}",
        pct(&m2),
        mean(&e_off),
        mean(&e_on),
        m2.at_least(FLOOR)
    );
    let bm = |l: &Life| per_1k(l.bush.meals);
    let bs = |l: &Life| per_1k(l.bush.sleeps);
    let m3m = Interval::change(&column(&r.off, bm), &column(&r.on, bm))?;
    let m3s = Interval::change(&column(&r.off, bs), &column(&r.on, bs))?;
    println!(
        "M3 bush meals per 1k {} : {}",
        pct(&m3m),
        m3m.at_least(FLOOR)
    );
    println!(
        "M3 bush sleeps per 1k {} (raw means {:.2} -> {:.2}), upper <= {}: {}",
        pct(&m3s),
        mean(&column(&r.off, bs)),
        mean(&column(&r.on, bs)),
        -FLOOR,
        m3s.at_most(-FLOOR)
    );
    diagnostics(r);
    Ok(m1)
}

/// Reported, not judged (D168): the three home rules, and carry arms P, M
/// meals and settle steps (arms in `ARMS` order: E, P, M).
fn diagnostics(r: &Run) {
    for (name, t) in [("off", &r.trials_off), ("on", &r.trials_on)] {
        let n = t.len();
        let right = |places: std::ops::Range<usize>, last: bool| -> usize {
            t.iter()
                .map(|s| {
                    places
                        .clone()
                        .filter(|&i| if last { s[i].last } else { s[i].asked })
                        .count()
                })
                .sum()
        };
        println!(
            "   home rules {name}@100: home {}/{n}, changed {}/{n}, strangers {}/{}; @300: home {}/{n}, changed {}/{n}, strangers {}/{}",
            right(0..1, false),
            right(1..2, false),
            right(2..5, false),
            3 * n,
            right(0..1, true),
            right(1..2, true),
            right(2..5, true),
            3 * n
        );
    }
    for (i, arm) in ["E", "P", "M"].iter().enumerate() {
        let col = |rows: &[Row], f: fn(&Unseen) -> f64| -> f64 {
            mean(&rows.iter().map(|x| f(&x.arms[i])).collect::<Vec<_>>())
        };
        let meals: fn(&Unseen) -> f64 = |u| f64::from(u.meals_first_1k);
        let settle: fn(&Unseen) -> f64 = |u| u.settle_step as f64;
        println!(
            "   carry {arm}: meals first 1k {:.1} -> {:.1}, settle step {:.0} -> {:.0}",
            col(&r.carry_off, meals),
            col(&r.carry_on, meals),
            col(&r.carry_off, settle),
            col(&r.carry_on, settle)
        );
    }
}

/// A bush-test count as a rate per 1,000 steps (D168 pins per-1k rates).
fn per_1k(count: u32) -> f64 {
    f64::from(count) * 1_000.0 / BUSH_STEPS as f64
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn csv(seeds: &[u64], r: &Run) -> String {
    let mut out = String::from(
        "seed,landmarks,home_wrong_100,home_wrong_300,bush_meals,bush_sleeps,home_100,changed_100,strangers_right_100,home_300,changed_300,strangers_right_300,carry_E_meals_1k,carry_P_meals_1k,carry_M_meals_1k,carry_E_settle,carry_P_settle,carry_M_settle\n",
    );
    let sets = [
        ("off", &r.off, &r.carry_off, &r.trials_off),
        ("on", &r.on, &r.carry_on, &r.trials_on),
    ];
    for (name, lives, carry, trials) in sets {
        for (((seed, l), c), t) in seeds.iter().zip(lives).zip(carry).zip(trials) {
            let strangers = |last: bool| {
                t[2..]
                    .iter()
                    .filter(|a| if last { a.last } else { a.asked })
                    .count()
            };
            let a = &c.arms;
            out.push_str(&format!(
                "{seed},{name},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                l.home.0,
                l.home.1,
                l.bush.meals,
                l.bush.sleeps,
                u8::from(t[0].asked),
                u8::from(t[1].asked),
                strangers(false),
                u8::from(t[0].last),
                u8::from(t[1].last),
                strangers(true),
                a[0].meals_first_1k,
                a[1].meals_first_1k,
                a[2].meals_first_1k,
                a[0].settle_step,
                a[1].settle_step,
                a[2].settle_step
            ));
        }
    }
    out
}

/// Home-test wrong after 100 steps, per seed, one thread each (D169 picks
/// by M1 alone, so the grid runs the home test only).
fn homes(seeds: &[u64], landmarks: Option<Landmarks>) -> Result<Vec<f64>, Error> {
    let setting = Setting::from(Recall {
        landmarks,
        ..Recall::default()
    });
    let rows: Vec<Result<f64, String>> = std::thread::scope(|s| {
        let hs: Vec<_> = seeds
            .iter()
            .map(|&seed| s.spawn(move || home_test(setting, seed)))
            .collect();
        hs.into_iter()
            .map(|h| match h.join() {
                Ok(Ok(((w, _), _))) => Ok(f64::from(w)),
                Ok(Err(e)) => Err(e.to_string()),
                Err(_) => Err("a worker panicked".into()),
            })
            .collect()
    });
    Ok(rows.into_iter().collect::<Result<_, _>>()?)
}

fn grid(seeds: &[u64]) -> Result<(), Error> {
    let off = homes(seeds, None)?;
    println!("off: mean wrong@100 {:.3}", mean(&off));
    for gain in GRID_GAIN {
        for cap in GRID_CAP {
            let on = homes(seeds, Some(Landmarks { gain, cap }))?;
            let m1 = raw(&off, &on)?;
            println!(
                "gain {gain} cap {cap}: wrong@100 {:.3}, on-off raw {:+.3} [{:+.3}, {:+.3}], limit: {}",
                mean(&on),
                m1.mid,
                m1.lo,
                m1.hi,
                m1.at_most(HOME_LIMIT)
            );
        }
    }
    Ok(())
}

fn execute(a: &Args) -> Result<(), Error> {
    if a.grid {
        return grid(&a.seeds);
    }
    let r = run(
        &a.seeds,
        Landmarks {
            gain: a.gain,
            cap: a.cap,
        },
    )?;
    println!(
        "landmarks gain {} cap {}, {} seeds",
        a.gain,
        a.cap,
        a.seeds.len()
    );
    report(&r)?;
    fs::create_dir_all(&a.out)?;
    fs::write(a.out.join("landmarks.csv"), csv(&a.seeds, &r))?;
    Ok(())
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse(&raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = execute(&args) {
        eprintln!("landmarks: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
