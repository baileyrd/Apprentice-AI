#!/usr/bin/env bash
# Reads every shard's sleep.csv under runs/ together (D189 judged once).
set -euo pipefail
: "${BLOCK:?no seed block is allocated (D189)}"
cargo build --release --bin sleep
./target/release/sleep --merge runs --expect "$BLOCK-$((BLOCK + 199))" | tee runs/report.txt
