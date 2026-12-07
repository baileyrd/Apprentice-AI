//! Growth: watch the mind develop over a life (cards #446 and #445, D96–D98).
//!
//! Lives the bush test's life (four upbringing worlds, then a new bush
//! world) twice on one seed, each run with its own dials and dial changes.
//! Writes both snapshot series as JSON and a self-contained page that plays
//! them side by side on one timeline.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};

use apprentice::dials::{Change, Dials};
use apprentice::growth::{Growth, Plan, grow};
use apprentice::life::{Setting, Stay};
use apprentice::memory::Recall;

const USAGE: &str = "\
usage: growth [--seed N] [--compare mushroom-off | --dials FILE [--dials FILE]]
              [--out DIR]

Lives the bush test's life on seed N (default 101, a spent seed) twice and
plays both side by side. With no flags: the default setting against
mushroom-off (the setting before D94). With --dials: each FILE is one run,
JSON {\"name\": ..., \"dials\": {...}, \"changes\": [{\"step\", \"dial\",
\"value\"}]}, every part optional (docs/dials); one FILE runs against the
defaults, two against each other. Snapshots every 25 steps. Writes
DIR/growth.json and DIR/growth.html (default DIR runs/growth).";

const TEMPLATE: &str = include_str!("growth.html");

type Error = Box<dyn std::error::Error>;

/// One run, as a file names it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunFile {
    name: Option<String>,
    #[serde(default)]
    dials: Dials,
    #[serde(default)]
    changes: Vec<Change>,
}

/// One run, as the page reads it.
#[derive(Serialize)]
struct Run {
    name: String,
    growth: Growth,
    /// Meals and sleeps per world.
    stays: Vec<(u32, u32)>,
}

#[derive(Serialize)]
struct Pair {
    runs: [Run; 2],
}

/// What the two runs are.
enum Pick {
    Compare(String),
    Files(Vec<PathBuf>),
}

fn base() -> Setting {
    Setting::from(Recall::default())
}

/// The second run of a named comparison.
fn compare(name: &str) -> Result<(String, Plan), String> {
    match name {
        "mushroom-off" => Ok((
            "mushroom off".into(),
            Plan::plain(Setting {
                mushroom: None,
                ..base()
            }),
        )),
        _ => Err(format!("unknown comparison: {name}")),
    }
}

/// A run file: its name (the file's stem if none) and plan.
fn load(path: &Path) -> Result<(String, Plan), Error> {
    let file: RunFile = serde_json::from_str(&fs::read_to_string(path)?)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned());
    let name = file.name.or(stem).unwrap_or_else(|| "run".into());
    let plan = Plan {
        base: base(),
        dials: file.dials,
        changes: file.changes,
    };
    Ok((name, plan))
}

fn plans(pick: &Pick) -> Result<[(String, Plan); 2], Error> {
    let default = || ("default".to_string(), Plan::plain(base()));
    Ok(match pick {
        Pick::Compare(name) => [default(), compare(name)?],
        Pick::Files(files) => match files.as_slice() {
            [b] => [default(), load(b)?],
            [a, b] => [load(a)?, load(b)?],
            _ => return Err("give one or two --dials files".into()),
        },
    })
}

fn run((name, plan): (String, Plan), seed: u64) -> Result<Run, Error> {
    let (growth, stays) = grow(&plan, seed).map_err(|e| format!("{name}: {e}"))?;
    let stays = stays.iter().map(|s: &Stay| (s.meals, s.sleeps)).collect();
    Ok(Run {
        name,
        growth,
        stays,
    })
}

fn parse(args: &[String]) -> Result<(u64, Pick, PathBuf), String> {
    let (mut seed, mut out) = (101, PathBuf::from("runs/growth"));
    let (mut other, mut files) = (None, Vec::new());
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--seed" => seed = value.parse().map_err(|_| format!("bad seed: {value}"))?,
            "--compare" => other = Some(value.clone()),
            "--dials" => files.push(PathBuf::from(value)),
            "--out" => out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    let pick = match (other, files.len()) {
        (Some(_), 1..) => return Err("--compare and --dials do not go together".into()),
        (_, 3..) => return Err("at most two --dials files".into()),
        (None, 1..) => Pick::Files(files),
        (other, _) => Pick::Compare(other.unwrap_or_else(|| "mushroom-off".into())),
    };
    if let Pick::Compare(name) = &pick {
        compare(name)?;
    }
    Ok((seed, pick, out))
}

fn execute(seed: u64, pick: &Pick, out: &Path) -> Result<(), Error> {
    let [a, b] = plans(pick)?;
    let json = serde_json::to_string(&Pair {
        runs: [run(a, seed)?, run(b, seed)?],
    })?;
    fs::create_dir_all(out)?;
    fs::write(out.join("growth.json"), &json)?;
    let page = page(&json);
    fs::write(out.join("growth.html"), page)?;
    println!("wrote {}/growth.{{json,html}}", out.display());
    Ok(())
}

/// The page with `json` inlined; `<` is escaped so no name in the data can
/// close the page's script.
fn page(json: &str) -> String {
    TEMPLATE.replace("/*GROWTH*/null", &json.replace('<', "\\u003c"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let (seed, pick, out) = match parse(&args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = execute(seed, &pick, &out) {
        eprintln!("growth: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_cannot_close_the_script() {
        let html = page(r#"{"name":"</script><b>x"}"#);
        assert!(!html.contains("</script><b>"));
        assert!(html.contains(r#"\u003c/script>\u003cb>x"#));
    }
}
