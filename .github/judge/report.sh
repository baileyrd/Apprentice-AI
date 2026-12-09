#!/usr/bin/env bash
# Reads every shard's landmarks.csv under runs/ together (D169 judged once).
set -euo pipefail
cargo build --release --bin landmarks
./target/release/landmarks --merge runs | tee runs/report.txt
