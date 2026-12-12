#!/usr/bin/env bash
# Reads every shard's prior.csv under runs/ together (D190, judged once).
set -euo pipefail
cargo build --release --bin prior
./target/release/prior --merge runs --expect 5301-5500 | tee runs/report.txt
