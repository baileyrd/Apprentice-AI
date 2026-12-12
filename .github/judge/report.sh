#!/usr/bin/env bash
# Reads every shard's prior.csv under runs/ together (D189, judged once).
set -euo pipefail
cargo build --release --bin prior
./target/release/prior --merge runs | tee runs/report.txt
