#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Staged waking mark 2 (docs/routing § Staged waking, D85): with no stages,
# the PR #19 lives on the spent seeds 1-100, 111-210 are byte-identical to
# main. Fails on any diff. Then the reported (not marked) wake log of staged
# bush lives on spent seeds 101-110.
set -euo pipefail
git fetch --depth=1 origin main
git worktree add -q ../main FETCH_HEAD
(cd ../main && cargo build --release --bin gate)
cargo build --release --bin gate --bin staged_grid
mkdir -p runs/main runs/branch
../main/target/release/gate --judge --out runs/main > runs/main.txt &
main=$!
./target/release/gate --judge --out runs/branch > runs/branch.txt &
branch=$!
./target/release/staged_grid --from 101 --seeds 10 --out runs/staged_grid > runs/staged_grid.txt &
grid=$!
wait "$main"
wait "$branch"
diff runs/main.txt runs/branch.txt
diff -r runs/main runs/branch
echo "mark 2 met: stdout and every output file identical to main ($(git -C ../main rev-parse --short HEAD))"
wait "$grid"
cat runs/staged_grid.txt
