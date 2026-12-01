$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path target | Out-Null
cargo test --locked | Tee-Object -FilePath target/test-output.txt
cargo run --release --locked --bin gen_site_data -- target/test-output.txt
