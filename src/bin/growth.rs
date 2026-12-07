//! Growth: watch the mind develop over a life (card #446, D96).
//!
//! Lives the bush test's life (four upbringing worlds, then a new bush
//! world) twice on one seed: as it is by default, and with one thing
//! changed. Writes both snapshot series as JSON and a self-contained page
//! that plays them side by side on one timeline.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Serialize;

use apprentice::growth::{Growth, grow};
use apprentice::life::{Setting, Stay};
use apprentice::memory::Recall;

const USAGE: &str = "\
usage: growth [--seed N] [--compare mushroom-off] [--out DIR]

Lives the bush test's life on seed N (default 101, a spent seed) twice: with
the default setting, and with one change (default and only choice:
mushroom-off, the setting before D94). Snapshots every 25 steps. Writes
DIR/growth.json and DIR/growth.html (default DIR runs/growth).";

const TEMPLATE: &str = include_str!("growth.html");

type Error = Box<dyn std::error::Error>;

/// One run, as the page reads it.
#[derive(Serialize)]
struct Run {
    name: &'static str,
    growth: Growth,
    /// Meals and sleeps per world.
    stays: Vec<(u32, u32)>,
}

#[derive(Serialize)]
struct Pair {
    runs: [Run; 2],
}

/// The second run's setting, by name.
fn compare(name: &str) -> Result<(&'static str, Setting), String> {
    let base = Setting::from(Recall::default());
    match name {
        "mushroom-off" => Ok((
            "mushroom off",
            Setting {
                mushroom: None,
                ..base
            },
        )),
        _ => Err(format!("unknown comparison: {name}")),
    }
}

fn run(name: &'static str, setting: Setting, seed: u64) -> Result<Run, Error> {
    let (growth, stays) = grow(setting, seed)?;
    let stays = stays.iter().map(|s: &Stay| (s.meals, s.sleeps)).collect();
    Ok(Run {
        name,
        growth,
        stays,
    })
}

fn parse(args: &[String]) -> Result<(u64, String, PathBuf), String> {
    let (mut seed, mut other, mut out) = (
        101,
        "mushroom-off".to_string(),
        PathBuf::from("runs/growth"),
    );
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--seed" => seed = value.parse().map_err(|_| format!("bad seed: {value}"))?,
            "--compare" => other = value.clone(),
            "--out" => out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    compare(&other)?;
    Ok((seed, other, out))
}

fn execute(seed: u64, other: &str, out: &Path) -> Result<(), Error> {
    let (name, setting) = compare(other)?;
    let base = run("default", Setting::from(Recall::default()), seed)?;
    let alt = run(name, setting, seed)?;
    let json = serde_json::to_string(&Pair { runs: [base, alt] })?;
    fs::create_dir_all(out)?;
    fs::write(out.join("growth.json"), &json)?;
    let page = TEMPLATE.replace("/*GROWTH*/null", &json);
    fs::write(out.join("growth.html"), page)?;
    println!("wrote {}/growth.{{json,html}}", out.display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let (seed, other, out) = match parse(&args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = execute(seed, &other, &out) {
        eprintln!("growth: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
