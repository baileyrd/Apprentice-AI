#!/usr/bin/env bash
# Reads every shard's net_fix.csv under runs/ together (judged once).
set -euo pipefail
cargo build --release --bin net_fix
./target/release/net_fix --merge runs | tee runs/report.txt
