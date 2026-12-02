//! 3D brain: which apprentice modules are awake, on a human brain.
//!
//! Reads the three CSVs that `staging --out DIR` writes and
//! embeds them with the region meshes (`brain.json`, made by
//! `tools/brain_mesh.py` from the Allen Human Reference Atlas 3D, CC BY 4.0)
//! into one self-contained page.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
usage: brain [--dir DIR] [--out FILE]

Reads DIR/wakes.csv, readings.csv and flats.csv (default runs/staging) and
writes a self-contained page to FILE (default runs/brain.html).";

const TEMPLATE: &str = include_str!("brain.html");
const MESH: &str = include_str!("brain.json");

type Error = Box<dyn std::error::Error>;

/// A JSON string literal; `<` is escaped so no text can close the script tag.
fn literal(text: &str) -> Result<String, Error> {
    Ok(serde_json::to_string(text)?.replace('<', "\\u003c"))
}

fn page(dir: &Path) -> Result<String, Error> {
    let read = |name: &str| {
        fs::read_to_string(dir.join(name)).map_err(|e| format!("{}: {e}", dir.join(name).display()))
    };
    let csv = format!(
        "{{wakes:{},readings:{},flats:{}}}",
        literal(&read("wakes.csv")?)?,
        literal(&read("readings.csv")?)?,
        literal(&read("flats.csv")?)?,
    );
    Ok(TEMPLATE
        .replacen("/*MESH*/null", MESH, 1)
        .replacen("/*CSV*/null", &csv, 1))
}

fn run() -> Result<(), Error> {
    let mut dir = PathBuf::from("runs/staging");
    let mut out = PathBuf::from("runs/brain.html");
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--dir" => dir = PathBuf::from(value()?),
            "--out" => out = PathBuf::from(value()?),
            _ => return Err(format!("unknown flag {flag}\n{USAGE}").into()),
        }
    }
    let html = page(&dir)?;
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&out, html)?;
    println!("wrote {}", out.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
