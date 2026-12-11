#!/usr/bin/env bash
# Reads every shard's hippo_prior.csv under runs/ together (D180 judged once).
set -euo pipefail
cargo build --release --bin hippo_prior
./target/release/hippo_prior --merge runs | tee runs/report.txt
