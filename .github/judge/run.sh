#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Card #1184/#633 (D154, D155): main's clone learner, unchanged, judged once
# on fresh seeds 4101-4300. Marks pinned in docs/hold § Re-judge main's
# learner at 800,000 steps (PR #88). Walking, its e-prop baseline and the GRU
# ceiling run 800,000 steps.
set -euo pipefail
cargo build --release --bin hold --bin facing
mkdir -p runs
B=./target/release
S="--from 4101 --seeds 200"
$B/hold --stage matching --judge $S > runs/matching.txt
$B/hold --stage turning --judge $S > runs/turning.txt
$B/hold --stage walking --judge $S --steps 800000 > runs/walking.txt &
w=$!
$B/facing --stage walking --gru $S --steps 800000 > runs/gru.txt &
g=$!
wait "$w"
wait "$g"
for f in matching turning walking gru; do echo "== $f"; cat "runs/$f.txt"; done
