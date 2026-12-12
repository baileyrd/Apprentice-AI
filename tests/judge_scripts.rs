//! The judge scripts must not simulate without an allocated seed block
//! (D190): a plain label run (only `SHARD`) stops before `cargo` is called.
//! Synthetic: `cargo` is a stub that records its calls.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// A directory this call alone creates (`create_dir` fails if the name is
/// taken), and removes when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let name = format!(
            "judge-scripts-{}-{nanos}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let dir = std::env::temp_dir().join(name);
        fs::create_dir(&dir).expect("exclusive scratch dir");
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(script: &str, env: &[(&str, &str)]) -> (bool, String) {
    let scratch = Scratch::new();
    let dir = &scratch.0;
    let log = dir.join("calls");
    let stub = dir.join("cargo");
    // Quoted, so a space in the temp path is safe.
    let body = format!("#!/bin/sh\necho \"$@\" >> '{}'\n", log.display());
    fs::write(&stub, body).expect("stub");
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).expect("chmod");
    let old = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(dir.clone()).chain(std::env::split_paths(&old)))
            .expect("PATH");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut cmd = Command::new("bash");
    cmd.arg(root.join(".github/judge").join(script))
        .current_dir(dir)
        .env("PATH", path)
        .env_remove("BLOCK");
    cmd.envs(env.iter().copied());
    let ok = cmd.output().expect("bash").status.success();
    (ok, fs::read_to_string(&log).unwrap_or_default())
}

#[test]
fn a_label_run_without_a_block_simulates_nothing() {
    for script in ["run.sh", "report.sh"] {
        let (ok, calls) = run(script, &[("SHARD", "0")]);
        assert!(!ok, "{script} must fail without BLOCK");
        assert!(calls.is_empty(), "{script} called cargo: {calls}");
    }
}

#[test]
fn an_allocated_block_reaches_the_build() {
    let (_, calls) = run("run.sh", &[("SHARD", "1"), ("BLOCK", "9000")]);
    assert!(calls.starts_with("build --release --bin prior"), "{calls}");
}
