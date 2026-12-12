#!/usr/bin/env bash
# Reads every shard's sleep.csv under runs/ together (D189 judged once).
set -euo pipefail
cargo build --release --bin sleep
./target/release/sleep --merge runs --expect 5101-5300 | tee runs/report.txt
