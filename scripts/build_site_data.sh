#!/usr/bin/env bash
set -euo pipefail
mkdir -p target
cargo test --locked | tee target/test-output.txt
cargo run --release --locked --bin gen_site_data -- target/test-output.txt
