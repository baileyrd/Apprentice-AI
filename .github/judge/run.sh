#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Neuromod routes, second tuning run (docs/neuromod-routes, D80): seeds
# 111-120 with the re-pinned home guard. The U2 parity check ran from
# 051499f (judge run on that commit).
set -euo pipefail
cargo run --release --bin neuromod_routes
