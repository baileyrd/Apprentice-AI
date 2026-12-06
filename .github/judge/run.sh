#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Card #1701 step 1 (docs/mushroom-felt, D87), spent seeds only.
# Mark 2: with no mushroom, the PR #19 lives on spent 1-100, 111-210 are
# byte-identical to main, and so are the stdouts of `mushroom --judge`
# (spent 1701-1900) and `staged_grid` (spent 101-110).
# Mark 3: with `Teach::Forecast` (the default), `mushroom_grid` and
# `mushroom_why` stdout are identical to main. Fails on any diff.
# Then the pinned tuning: `mushroom_why --tune` on spent 101-110.
set -euo pipefail
git fetch --depth=1 origin main
git worktree add -q ../main FETCH_HEAD
bins=(--bin gate --bin mushroom --bin staged_grid --bin mushroom_grid --bin mushroom_why)
(cd ../main && cargo build --release "${bins[@]}")
cargo build --release "${bins[@]}"
mkdir -p runs/main runs/branch
M=../main/target/release
B=./target/release
pids=()
$M/gate --judge --out runs/main > runs/main.txt & pids+=($!)
$B/gate --judge --out runs/branch > runs/branch.txt & pids+=($!)
$M/staged_grid --out runs/sg_main > runs/sg_main.txt & pids+=($!)
$B/staged_grid --out runs/sg_branch > runs/sg_branch.txt & pids+=($!)
$M/mushroom_grid > runs/grid_main.txt & pids+=($!)
$B/mushroom_grid > runs/grid_branch.txt & pids+=($!)
$M/mushroom_why > runs/why_main.txt & pids+=($!)
$B/mushroom_why > runs/why_branch.txt & pids+=($!)
$B/mushroom_why --tune > runs/tune.txt & pids+=($!)
$M/mushroom --judge > runs/mushroom_main.txt
$B/mushroom --judge > runs/mushroom_branch.txt
for p in "${pids[@]}"; do wait "$p"; done
diff runs/main.txt runs/branch.txt
diff -r runs/main runs/branch
diff runs/mushroom_main.txt runs/mushroom_branch.txt
diff runs/sg_main.txt runs/sg_branch.txt
echo "mark 2 met: gate stdout and every output file, mushroom --judge and staged_grid stdout identical to main ($(git -C ../main rev-parse --short HEAD))"
diff runs/grid_main.txt runs/grid_branch.txt
diff runs/why_main.txt runs/why_branch.txt
echo "mark 3 met: mushroom_grid and mushroom_why stdout identical to main"
cat runs/tune.txt
