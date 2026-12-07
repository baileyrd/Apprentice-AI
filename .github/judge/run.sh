#!/usr/bin/env bash
# The long run for this branch's PR. Add the `judge` label to the PR to run
# it once on GitHub (long runs go there). Output: the `judge` artifact
# (stdout plus runs/).
#
# Card #1708 seasons world: judged once on fresh seeds 3901-4100 (Nano's OK
# 2026-12-07, D143), season length 250 (D142), marks pinned in
# docs/seasons/README.md (D137). Smoke was spent 101-102; byte identity and
# tuning were run 47825889725. Judged: run 47845399191 (D149). Seeds are
# spent once (D13, D14): do not add the label again.
set -euo pipefail
cargo build --release --bin seasons
mkdir -p runs
./target/release/seasons --seeds 3901-4100 --length 250 --out runs/seasons_judged | tee runs/seasons_judged.txt
