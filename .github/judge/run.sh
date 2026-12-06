#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Mushroom route mark 2 (docs/routing § Mushroom route, D86): with no
# mushroom, the PR #19 lives on the spent seeds 1-100, 111-210 are
# byte-identical to main, and so are the stdouts of `mushroom --judge`
# (spent 1701-1900) and `staged_grid` (spent 101-110). Fails on any diff.
# Then the reported (not marked) bush lives, mushroom on vs off, on spent
# seeds 101-110.
set -euo pipefail
git fetch --depth=1 origin main
git worktree add -q ../main FETCH_HEAD
(cd ../main && cargo build --release --bin gate --bin mushroom --bin staged_grid)
cargo build --release --bin gate --bin mushroom --bin staged_grid --bin mushroom_grid
mkdir -p runs/main runs/branch
../main/target/release/gate --judge --out runs/main > runs/main.txt &
main=$!
./target/release/gate --judge --out runs/branch > runs/branch.txt &
branch=$!
../main/target/release/staged_grid --out runs/sg_main > runs/sg_main.txt &
sg_main=$!
./target/release/staged_grid --out runs/sg_branch > runs/sg_branch.txt &
sg_branch=$!
./target/release/mushroom_grid > runs/mushroom_grid.txt &
grid=$!
../main/target/release/mushroom --judge > runs/mushroom_main.txt
./target/release/mushroom --judge > runs/mushroom_branch.txt
wait "$main"
wait "$branch"
wait "$sg_main"
wait "$sg_branch"
diff runs/main.txt runs/branch.txt
diff -r runs/main runs/branch
diff runs/mushroom_main.txt runs/mushroom_branch.txt
diff runs/sg_main.txt runs/sg_branch.txt
echo "mark 2 met: gate stdout and every output file, mushroom --judge and staged_grid stdout identical to main ($(git -C ../main rev-parse --short HEAD))"
wait "$grid"
cat runs/mushroom_grid.txt
