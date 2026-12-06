#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Card #1702 (docs/changing-world, D92), spent seeds only; the fresh block
# 2901-3100 is not wired here until Nano OKs it. Earlier runs on this PR:
# #1701 step 1 (47661096717, head 55fbabf), step 2 (47686846108, head 8ec8c1e).
# Byte-identity guards against main: `adapt --change walls` and
# `--change food` stdout and output files; `mushroom_felt` smoke on 101-102.
# Then the `mushroom_adapt` smoke on spent 101-102 (no reading).
set -euo pipefail
git fetch --depth=1 origin main
git worktree add -q ../main FETCH_HEAD
(cd ../main && cargo build --release --bin adapt)
cargo build --release --bin adapt --bin mushroom_felt --bin mushroom_adapt
mkdir -p runs
M=../main/target/release
B=./target/release
pids=()
for c in walls food; do
  $M/adapt --change $c --out runs/adapt_main_$c > runs/adapt_main_$c.txt & pids+=($!)
  $B/adapt --change $c --out runs/adapt_branch_$c > runs/adapt_branch_$c.txt & pids+=($!)
done
$B/mushroom_felt --range 101-102 --out runs/felt_smoke > runs/felt_smoke.txt & pids+=($!)
$B/mushroom_adapt --range 101-102 --out runs/adapt_smoke > runs/adapt_smoke.txt & pids+=($!)
for p in "${pids[@]}"; do wait "$p"; done
for c in walls food; do
  diff runs/adapt_main_$c.txt runs/adapt_branch_$c.txt
  diff -r runs/adapt_main_$c runs/adapt_branch_$c
done
echo "adapt guards met: walls and food stdout and files identical to main ($(git -C ../main rev-parse --short HEAD))"
cat runs/felt_smoke.txt
cat runs/adapt_smoke.txt
