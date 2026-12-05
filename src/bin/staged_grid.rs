//! Staged waking in the grid (docs/routing § Staged waking, D85): lives a
//! bush life staged from birth and prints when each stage woke, beside the
//! same life with every stage awake. Reported, not judged: spent seeds only.
//! Writes DIR/{wakes,readings,flats}.csv in the D66 format, world `grid`.

use std::fs;
use std::process::ExitCode;

use apprentice::apprentice::{Apprentice, Drives};
use apprentice::life::{self, Learner, Stay};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;
use apprentice::staging::{Label, Regions, Rule, STAGES, Stages};

const USAGE: &str = "\
usage: staged_grid [--from SEED] [--seeds N] [--steps S] [--out DIR]

Spent seeds FROM..FROM+N-1 (default 101..110). Lives S bush steps (default
20,000) staged from birth and always awake. Writes DIR/{wakes,readings,
flats}.csv (default DIR: runs/staged_grid).";

struct Args {
    from: u64,
    seeds: u64,
    steps: usize,
    out: String,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        from: 101,
        seeds: 10,
        steps: 20_000,
        out: "runs/staged_grid".into(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = |e: std::num::ParseIntError| format!("{flag}: {e}");
        match flag.as_str() {
            "--from" => a.from = value.parse().map_err(bad)?,
            "--seeds" => a.seeds = value.parse().map_err(bad)?,
            "--steps" => a.steps = value.parse().map_err(bad)?,
            "--out" => a.out = value,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    Ok(a)
}

/// One bush life under `stages`, and what staging logged.
fn live(seed: u64, steps: usize, stages: Stages) -> Result<(Stay, Stages), String> {
    let model = Memory::new(Rates::default(), Recall::default());
    let mut mind: Learner = Apprentice::with_model(Drives::default(), model, seed).staged(stages);
    let stay = life::live(&mut mind, life::bushes(), seed, steps).map_err(|e| e.to_string())?;
    let stages = mind.stages().cloned().ok_or("staging lost")?;
    Ok((stay, stages))
}

/// A stage's regions, joined so the CSV stays one column.
fn name(r: Regions) -> String {
    r.iter()
        .map(|x| format!("{x:?}"))
        .collect::<Vec<_>>()
        .join("+")
}

fn label(l: Option<Label>) -> &'static str {
    match l {
        None => "birth",
        Some(Label::Mastered) => "mastered",
        Some(Label::Stuck) => "stuck",
        Some(Label::NoiseLimited) => "noise_limited",
    }
}

fn write(out: &str, rows: &[(u64, Stages)]) -> Result<(), String> {
    fs::create_dir_all(out).map_err(|e| format!("{out}: {e}"))?;
    let mut wakes = String::from("seed,world,region,step,reason\n");
    let mut readings = String::from("seed,world,region,step,error\n");
    let mut flats = String::from("seed,world,region,step,label\n");
    for (seed, s) in rows {
        for w in &s.wakes {
            let (r, why) = (name(w.region), label(w.because));
            wakes += &format!("{seed},grid,{r},{},{why}\n", w.step);
        }
        for x in &s.readings {
            let r = name(x.region);
            readings += &format!("{seed},grid,{r},{},{:.4}\n", x.step, x.error);
        }
        for f in &s.flats {
            let (r, l) = (name(f.region), label(Some(f.label)));
            flats += &format!("{seed},grid,{r},{},{l}\n", f.step);
        }
    }
    for (file, text) in [("wakes", wakes), ("readings", readings), ("flats", flats)] {
        let path = format!("{out}/{file}.csv");
        fs::write(&path, text).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(())
}

fn run(a: &Args) -> Result<(), String> {
    let rule = Rule::default();
    println!("seed  woke at (stages 2-4)        sleeps staged/always  meals staged/always");
    let mut rows = Vec::new();
    for seed in a.from..a.from + a.seeds {
        let (staged, stages) = live(seed, a.steps, Stages::new(rule))?;
        let (always, _) = live(seed, a.steps, Stages::always(rule))?;
        let woke: Vec<String> = STAGES[1..]
            .iter()
            .map(|&r| {
                stages
                    .wakes
                    .iter()
                    .find(|w| w.region == r)
                    .map_or("-".into(), |w| format!("{}({})", w.step, label(w.because)))
            })
            .collect();
        println!(
            "{seed:>4}  {:<28}  {:>6}/{:<6}        {:>6}/{:<6}",
            woke.join(" "),
            staged.sleeps,
            always.sleeps,
            staged.meals,
            always.meals
        );
        rows.push((seed, stages));
    }
    write(&a.out, &rows)
}

fn main() -> ExitCode {
    let result = parse().and_then(|a| run(&a));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}
