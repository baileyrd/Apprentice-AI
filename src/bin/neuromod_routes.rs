//! Neuromod routes (docs/neuromod-routes, D76–D78): do the broadcast
//! signals, as a gain on learning valence and cry worth, help?
//!
//! Tuning (default): seeds 111–120 (D80), one sensitivity at a time from
//! {0, 0.25, 1, 4}, picked by the rule pinned in the doc. Judging
//! (`--judge --range LIST`): the tuned candidate M against the plain
//! apprentice P, paired per seed, on the shared life and the caregiver life.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;

use apprentice::apprentice::{Apprentice, CryDrive, Drives, Modulation};
use apprentice::caregiver::{self, Arm, Report};
use apprentice::judge::{Interval, Verdict, seed_list};
use apprentice::life::{BUSH_STEPS, Life, Measure, Setting, bushes, lives_under};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;
use apprentice::neuromod::Sensitivity;

const USAGE: &str = "\
usage: neuromod_routes [--judge --range LIST] [--out DIR]

Without --judge: tunes on seeds 111-120 (D80) (docs/neuromod-routes § Tuning) and
prints each candidate's means and the four picks. With --judge --range LIST
(e.g. 2501-2700): judges the tuned candidate (TUNED in this file) against
the plain apprentice once, prints each mark's verdict and writes
DIR/neuromod_routes.csv (default DIR: runs/neuromod-routes).";

type Error = Box<dyn std::error::Error>;

/// A named per-seed measure of a caregiver life.
type CareMeasure = (&'static str, fn(&Report) -> f64);

/// Sensitivities tried for each signal (D77).
const GRID: [f64; 3] = [0.25, 1.0, 4.0];
/// A tuning guard: at most this times P's mean.
const GUARD: f64 = 1.10;
/// The valence home guard: at most this many more wrong answers per home
/// test than P, on average (D80, D15's scale).
const HOME_GUARD: f64 = 0.25;
/// Tuning seeds (D80; the first run used 101–110 and found no candidate).
const TUNING: std::ops::RangeInclusive<u64> = 111..=120;
/// The cry's innate urge in the caregiver life (D57).
const URGE: f64 = 0.5;
/// Raw paired difference in home-test wrong answers the upper 90% bound
/// may reach (D15).
const HOME_LIMIT: f64 = 0.25;

/// The tuned candidate M, from the second tuning run (seeds 111–120, D80;
/// judge run 47410274524), set before judging.
const TUNED: Modulation = Modulation {
    valence: Sensitivity {
        reward: 0.0,
        alarm: 1.0,
        bonding: 0.0,
        stress: 0.25,
    },
    cry: Sensitivity {
        reward: 0.0,
        alarm: 0.0,
        bonding: 0.0,
        stress: 0.0,
    },
};

/// Which of the four tuned sensitivities.
#[derive(Debug, Clone, Copy)]
enum Knob {
    ValenceAlarm,
    ValenceStress,
    CryBonding,
    CryStress,
}

impl Knob {
    /// The modulation with only this knob at `x`.
    fn set(self, x: f64) -> Modulation {
        let mut m = Modulation::default();
        match self {
            Knob::ValenceAlarm => m.valence.alarm = x,
            Knob::ValenceStress => m.valence.stress = x,
            Knob::CryBonding => m.cry.bonding = x,
            Knob::CryStress => m.cry.stress = x,
        }
        m
    }
}

fn drives(m: Option<Modulation>) -> Drives {
    Drives {
        modulation: m,
        ..Drives::default()
    }
}

fn setting(m: Option<Modulation>) -> Setting {
    Setting {
        recall: Recall::default(),
        drives: drives(m),
    }
}

/// One caregiver life: the last quarter's report.
fn raised(m: Option<Modulation>, arm: Arm, seed: u64) -> Result<Report, String> {
    let cry = CryDrive {
        urge: URGE,
        ..CryDrive::default()
    };
    let mut mind = Apprentice::with_model(
        drives(m),
        Memory::new(Rates::default(), Recall::default()),
        seed,
    )
    .crying(cry);
    let moments = caregiver::raise(&mut mind, bushes(), seed, BUSH_STEPS, arm)
        .map_err(|e| format!("seed {seed}: {e}"))?;
    Ok(caregiver::report(&moments))
}

/// Caregiver lives of every seed under each of `ms` with `arm`, spread over
/// the machine's cores, in seed order.
fn raise_all(
    seeds: &[u64],
    ms: &[Option<Modulation>],
    arm: Arm,
) -> Result<Vec<Vec<Report>>, String> {
    let workers = thread::available_parallelism().map_or(1, |n| n.get());
    let chunk = seeds.len().div_ceil(workers).max(1);
    let one = |seed: u64| -> Result<Vec<Report>, String> {
        ms.iter().map(|&m| raised(m, arm, seed)).collect()
    };
    let parts: Vec<Result<Vec<Vec<Report>>, String>> = thread::scope(|scope| {
        let handles: Vec<_> = seeds
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(|&s| one(s)).collect()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or(Err("a worker panicked".into())))
            .collect()
    });
    let mut all = Vec::new();
    for part in parts {
        all.extend(part?);
    }
    Ok(all)
}

/// Needy-step cries in the last quarter.
fn needy_cries(r: &Report) -> f64 {
    (r.cry_rate * f64::from(r.needy)).round()
}

fn mean(xs: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = xs.fold((0.0, 0usize), |(s, n), x| (s + x, n + 1));
    sum / n.max(1) as f64
}

/// The tuning rule's pick among `means` (index 0 is P, value 0): the best
/// `score` among candidates within the guards; ties to the smaller value.
fn pick(values: &[f64], score: &[f64], ok: &[bool], lower_is_better: bool) -> f64 {
    let mut best = 0;
    for i in 1..values.len() {
        let better = if lower_is_better {
            score[i] < score[best]
        } else {
            score[i] > score[best]
        };
        if ok[i] && better {
            best = i;
        }
    }
    values[best]
}

/// Columns of the `k`th knob's candidates, P (column 0) first, when every
/// knob's grid follows P in order.
fn columns(k: usize) -> Vec<usize> {
    std::iter::once(0)
        .chain((0..GRID.len()).map(|j| 1 + k * GRID.len() + j))
        .collect()
}

fn tune() -> Result<Modulation, Error> {
    let seeds: Vec<u64> = TUNING.collect();
    let values: Vec<f64> = std::iter::once(0.0).chain(GRID).collect();
    let mut m = Modulation::default();

    // Shared life: valence knobs. P first, then each knob's grid.
    let knobs = [Knob::ValenceAlarm, Knob::ValenceStress];
    let mut settings = vec![setting(None)];
    for k in knobs {
        settings.extend(GRID.iter().map(|&x| setting(Some(k.set(x)))));
    }
    let rows = lives_under(&seeds, &settings)?;
    let col = |i: usize, f: fn(&Life) -> f64| mean(rows.iter().map(|(_, l)| f(&l[i])));
    let bush = |l: &Life| f64::from(l.bush.sleeps);
    let raised = |l: &Life| f64::from(l.raised_sleeps(false));
    let home = |l: &Life| f64::from(l.home.0);
    println!(
        "shared life, seeds {TUNING:?}: means of bush test sleeps, bush upbringing sleeps, home wrong (100)"
    );
    for (k, knob) in knobs.iter().enumerate() {
        let idx = columns(k);
        let score: Vec<f64> = idx.iter().map(|&i| col(i, bush)).collect();
        let ok: Vec<bool> = idx
            .iter()
            .map(|&i| {
                col(i, raised) <= GUARD * col(0, raised)
                    && col(i, home) <= col(0, home) + HOME_GUARD
            })
            .collect();
        for (j, &i) in idx.iter().enumerate() {
            println!(
                "  {knob:?} {:<5} bush {:7.2}  upbringing {:7.2}  home {:5.2}  guards {}",
                values[j],
                col(i, bush),
                col(i, raised),
                col(i, home),
                if ok[j] { "ok" } else { "fail" }
            );
        }
        let x = pick(&values, &score, &ok, true);
        println!("  pick {knob:?} = {x}");
        m = merge(m, knob.set(x));
    }

    // Caregiver life: cry knobs.
    let knobs = [Knob::CryBonding, Knob::CryStress];
    let mut ms = vec![None];
    for k in knobs {
        ms.extend(GRID.iter().map(|&x| Some(k.set(x))));
    }
    let reports = raise_all(&seeds, &ms, Arm::Attentive)?;
    let col = |i: usize, f: fn(&Report) -> f64| mean(reports.iter().map(|r| f(&r[i])));
    let sleeps = |r: &Report| f64::from(r.sleeps) + 1.0;
    println!("caregiver life (attentive), seeds {TUNING:?}: means of needy-step cries, sleeps + 1");
    for (k, knob) in knobs.iter().enumerate() {
        let idx = columns(k);
        let score: Vec<f64> = idx.iter().map(|&i| col(i, needy_cries)).collect();
        let ok: Vec<bool> = idx
            .iter()
            .map(|&i| col(i, sleeps) <= GUARD * col(0, sleeps))
            .collect();
        for (j, &i) in idx.iter().enumerate() {
            println!(
                "  {knob:?} {:<5} cries {:7.2}  sleeps+1 {:6.2}  guard {}",
                values[j],
                col(i, needy_cries),
                col(i, sleeps),
                if ok[j] { "ok" } else { "fail" }
            );
        }
        let x = pick(&values, &score, &ok, false);
        println!("  pick {knob:?} = {x}");
        m = merge(m, knob.set(x));
    }
    println!("M = {m:?}");
    Ok(m)
}

/// Each knob of `b` that is set, over `a`.
fn merge(a: Modulation, b: Modulation) -> Modulation {
    let or = |x: f64, y: f64| if y != 0.0 { y } else { x };
    let both = |a: Sensitivity, b: Sensitivity| Sensitivity {
        reward: or(a.reward, b.reward),
        alarm: or(a.alarm, b.alarm),
        bonding: or(a.bonding, b.bonding),
        stress: or(a.stress, b.stress),
    };
    Modulation {
        valence: both(a.valence, b.valence),
        cry: both(a.cry, b.cry),
    }
}

/// Typical change M vs P of paired `base`/`test`, and the raw mean
/// difference.
fn paired(base: &[f64], test: &[f64]) -> Result<(Interval, Interval), Error> {
    let diffs: Vec<f64> = test.iter().zip(base).map(|(t, b)| t - b).collect();
    Ok((Interval::change(base, test)?, Interval::mean(&diffs)?))
}

fn shown(i: &Interval, raw: &Interval) -> String {
    format!(
        "{:+.0}% [{:+.0}%, {:+.0}%], raw {:+.2} [{:+.2}, {:+.2}]",
        100.0 * i.mid,
        100.0 * i.lo,
        100.0 * i.hi,
        raw.mid,
        raw.lo,
        raw.hi
    )
}

/// One mark: its line, and its verdict.
fn mark(
    name: &str,
    base: &[f64],
    test: &[f64],
    verdict: fn(&Interval) -> Verdict,
) -> Result<Verdict, Error> {
    let (c, raw) = paired(base, test)?;
    let v = verdict(&c);
    println!("{name}: {} -> {v}", shown(&c, &raw));
    Ok(v)
}

fn judge(seeds: &[u64], m: Modulation, out: &PathBuf) -> Result<(), Error> {
    if m == Modulation::default() {
        println!("no candidate: every tuned sensitivity is 0; nothing judged (D77)");
        return Ok(());
    }
    let lives = lives_under(seeds, &[setting(None), setting(Some(m))])?;
    let attentive = raise_all(seeds, &[None, Some(m)], Arm::Attentive)?;
    let ignoring = raise_all(seeds, &[None, Some(m)], Arm::Ignoring)?;
    let life = |i: usize, f: fn(&Life) -> f64| -> Vec<f64> {
        lives.iter().map(|(_, l)| f(&l[i])).collect()
    };
    let care = |rs: &[Vec<Report>], i: usize, f: fn(&Report) -> f64| -> Vec<f64> {
        rs.iter().map(|r| f(&r[i])).collect()
    };

    println!(
        "M = {m:?}; seeds {}..{} ({}), paired M vs P",
        seeds[0],
        seeds[seeds.len() - 1],
        seeds.len()
    );
    let down10 = |i: &Interval| i.at_most(-0.10);
    let up10 = |i: &Interval| i.at_most(0.10);
    let gain10 = |i: &Interval| i.at_least(0.10);

    let bush = |l: &Life| f64::from(l.bush.sleeps);
    let v1 = mark(
        "1. headline: bush test sleeps <= -10%",
        &life(0, bush),
        &life(1, bush),
        down10,
    )?;
    println!("2. each at most +10%:");
    let guards: [Measure; 4] = [
        ("   bush upbringing sleeps", |l| {
            f64::from(l.raised_sleeps(false))
        }),
        ("   barren test sleeps", |l| f64::from(l.barren.sleeps)),
        ("   barren upbringing sleeps", |l| {
            f64::from(l.raised_sleeps(true))
        }),
        ("   home-test wrong (100 steps)", |l| f64::from(l.home.0)),
    ];
    let mut v2 = Verdict::Met;
    for (name, f) in guards {
        let v = mark(name, &life(0, f), &life(1, f), up10)?;
        v2 = worst(v2, v);
    }
    let home = |l: &Life| f64::from(l.home.0);
    let diffs: Vec<f64> = life(1, home)
        .iter()
        .zip(life(0, home))
        .map(|(t, b)| t - b)
        .collect();
    let raw = Interval::mean(&diffs)?;
    let v3 = raw.at_most(HOME_LIMIT);
    println!(
        "3. D15 home-test wrong, raw M - P {:+.3} [{:+.3}, {:+.3}], upper <= +{HOME_LIMIT} -> {v3}",
        raw.mid, raw.lo, raw.hi
    );
    let v4 = mark(
        "4. headline: caregiver needy-step cries >= +10%",
        &care(&attentive, 0, needy_cries),
        &care(&attentive, 1, needy_cries),
        gain10,
    )?;
    let sleeps = |r: &Report| f64::from(r.sleeps);
    let v5 = mark(
        "5. caregiver last-quarter sleeps <= +10%",
        &care(&attentive, 0, sleeps),
        &care(&attentive, 1, sleeps),
        up10,
    )?;

    println!("Reported only, M vs P:");
    let shared: [Measure; 4] = [
        ("bush meals", |l| f64::from(l.bush.meals)),
        ("barren false hopes", |l| f64::from(l.barren.hopes)),
        ("home-test wrong (300 steps)", |l| f64::from(l.home.1)),
        ("barren meals", |l| f64::from(l.barren.meals)),
    ];
    for (name, f) in shared {
        let (c, raw) = paired(&life(0, f), &life(1, f))?;
        println!("  {name}: {}", shown(&c, &raw));
    }
    let caring: [CareMeasure; 4] = [
        ("whole-life cries", |r| f64::from(r.life_cries)),
        ("meals from the caregiver", |r| f64::from(r.fed)),
        ("bits", |r| r.bits),
        ("mean energy", |r| r.mean_energy),
    ];
    for (arm, rs) in [("attentive", &attentive), ("ignoring", &ignoring)] {
        for (name, f) in caring {
            let (b, t) = (care(rs, 0, f), care(rs, 1, f));
            println!(
                "  {arm} {name}: P {:.3} -> M {:.3} (means)",
                mean(b.into_iter()),
                mean(t.into_iter())
            );
        }
        let (b, t) = (care(rs, 0, needy_cries), care(rs, 1, needy_cries));
        let (c, raw) = paired(&b, &t)?;
        println!("  {arm} needy-step cries: {}", shown(&c, &raw));
        let waits = |i: usize| -> String {
            let answered: Vec<f64> = rs
                .iter()
                .map(|r| r[i].wait)
                .filter(|w| w.is_finite())
                .collect();
            if answered.is_empty() {
                "none answered".into()
            } else {
                format!("{:.2}", mean(answered.into_iter()))
            }
        };
        println!(
            "  {arm} wait for help: P {} -> M {} (mean over seeds with a spell answered)",
            waits(0),
            waits(1)
        );
    }

    println!("{}", reading(v1, v2, v3, v4, v5));
    fs::create_dir_all(out)?;
    fs::write(
        out.join("neuromod_routes.csv"),
        csv(seeds, &lives, &attentive),
    )?;
    Ok(())
}

/// The worse of two verdicts: missed, then unclear, then met.
fn worst(a: Verdict, b: Verdict) -> Verdict {
    match (a, b) {
        (Verdict::Missed, _) | (_, Verdict::Missed) => Verdict::Missed,
        (Verdict::Unclear, _) | (_, Verdict::Unclear) => Verdict::Unclear,
        _ => Verdict::Met,
    }
}

/// The pinned reading (docs/neuromod-routes § Reading).
fn reading(v1: Verdict, v2: Verdict, v3: Verdict, v4: Verdict, v5: Verdict) -> &'static str {
    let met = |v: Verdict| v == Verdict::Met;
    if v3 == Verdict::Missed {
        return "Reading: 3 missed -> stays off (D15 hard limit)";
    }
    if v2 == Verdict::Missed || v5 == Verdict::Missed {
        return "Reading: a guard missed -> stays off; offer keep-off-as-experiment or delete";
    }
    if met(v2) && met(v3) && met(v5) && (met(v1) || met(v4)) {
        return "Reading: guards met and a headline met -> recommend M on by default (own PR, Nano's OK)";
    }
    "Reading: no headline met with every guard met, nothing missed -> stays off as an experiment setting"
}

fn csv(seeds: &[u64], lives: &[(u64, Vec<Life>)], care: &[Vec<Report>]) -> String {
    let mut out = String::from(
        "seed,arm,bush_sleeps,bush_raised_sleeps,barren_sleeps,barren_raised_sleeps,home_wrong_100,home_wrong_300,bush_meals,barren_hopes,care_needy_cries,care_sleeps,care_cries,care_fed\n",
    );
    for (k, &seed) in seeds.iter().enumerate() {
        for (i, name) in ["P", "M"].iter().enumerate() {
            let l = &lives[k].1[i];
            let r = &care[k][i];
            out.push_str(&format!(
                "{seed},{name},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                l.bush.sleeps,
                l.raised_sleeps(false),
                l.barren.sleeps,
                l.raised_sleeps(true),
                l.home.0,
                l.home.1,
                l.bush.meals,
                l.barren.hopes,
                needy_cries(r),
                r.sleeps,
                r.cries,
                r.fed,
            ));
        }
    }
    out
}

fn execute(args: &[String]) -> Result<(), Error> {
    let mut judging = false;
    let mut range = None;
    let mut out = PathBuf::from("runs/neuromod-routes");
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if flag == "--judge" {
            judging = true;
            continue;
        }
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--range" => range = Some(seed_list(value)?),
            "--out" => out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}").into()),
        }
    }
    match (judging, range) {
        (false, None) => tune().map(|_| ()),
        (true, Some(seeds)) => judge(&seeds, TUNED, &out),
        _ => Err("--judge and --range go together".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if let Err(e) = execute(&args) {
        eprintln!("neuromod_routes: {e}\n\n{USAGE}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_takes_the_best_within_guards_ties_to_smaller() {
        let values = [0.0, 0.25, 1.0, 4.0];
        // Lower is better; 4.0 is best but fails its guard; 0.25 and 1.0 tie.
        assert_eq!(
            pick(
                &values,
                &[10.0, 8.0, 8.0, 1.0],
                &[true, true, true, false],
                true
            ),
            0.25
        );
        // Nothing beats P.
        assert_eq!(pick(&values, &[1.0, 2.0, 3.0, 4.0], &[true; 4], true), 0.0);
        // Higher is better.
        assert_eq!(pick(&values, &[1.0, 2.0, 3.0, 2.0], &[true; 4], false), 1.0);
    }

    #[test]
    fn columns_follow_p_then_each_knobs_grid() {
        assert_eq!(columns(0), vec![0, 1, 2, 3]);
        assert_eq!(columns(1), vec![0, 4, 5, 6]);
    }

    #[test]
    fn merge_keeps_each_set_knob() {
        let m = merge(Knob::ValenceAlarm.set(1.0), Knob::CryStress.set(4.0));
        assert_eq!(m.valence.alarm, 1.0);
        assert_eq!(m.cry.stress, 4.0);
        assert_eq!(m.valence.stress, 0.0);
    }
}
