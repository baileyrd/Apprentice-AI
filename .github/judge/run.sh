#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Neuromod routes (docs/neuromod-routes, D77, D78, D80): the tuned M
# against P, once, on 200 fresh seeds 2501-2700.
set -euo pipefail
cargo run --release --bin neuromod_routes -- --judge --range 2501-2700 --out runs/neuromod-routes
