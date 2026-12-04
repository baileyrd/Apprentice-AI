#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Routing mark 2 (docs/routing, D75): with no table, the PR #19 lives on the
# spent seeds 1-100, 111-210 are byte-identical to main. Fails on any diff.
set -euo pipefail
git fetch --depth=1 origin main
git worktree add -q ../main FETCH_HEAD
(cd ../main && cargo build --release --bin gate)
cargo build --release --bin gate
mkdir -p runs/main runs/branch
../main/target/release/gate --judge --out runs/main > runs/main.txt &
main=$!
./target/release/gate --judge --out runs/branch > runs/branch.txt &
branch=$!
wait "$main"
wait "$branch"
diff runs/main.txt runs/branch.txt
diff -r runs/main runs/branch
echo "mark 2 met: stdout and every output file identical to main ($(git -C ../main rev-parse --short HEAD))"
