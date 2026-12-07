#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Card #1184 (D113, D114): the clone learner with look merging (merge 0.5),
# judged once on fresh seeds 3301-3500, marks pinned in docs/hold § Re-judge
# with look merging. Walking and its GRU ceiling run 800,000 steps.
set -euo pipefail
cargo build --release --bin hold --bin facing
mkdir -p runs
B=./target/release
S="--from 3301 --seeds 200"
$B/hold --stage matching --judge $S --merge 0.5 > runs/matching.txt
$B/hold --stage turning --judge $S --merge 0.5 > runs/turning.txt
$B/hold --stage walking --judge $S --merge 0.5 --steps 800000 > runs/walking.txt &
w=$!
$B/facing --stage walking --gru $S --steps 800000 > runs/gru.txt &
g=$!
wait "$w"
wait "$g"
for f in matching turning walking gru; do echo "== $f"; cat "runs/$f.txt"; done
