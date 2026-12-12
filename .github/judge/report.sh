#!/usr/bin/env bash
# Reads every shard's sleep.csv under runs/ together (D189 judged once).
set -euo pipefail
cargo build --release --bin sleep
./target/release/sleep --merge runs | tee runs/report.txt
