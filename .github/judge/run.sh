#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Neuromod routes (docs/neuromod-routes, D77): tuning on spent seeds
# 101-110. The judging run on 2501-2700 replaces this once TUNED is set.
set -euo pipefail
cargo run --release --bin neuromod_routes
