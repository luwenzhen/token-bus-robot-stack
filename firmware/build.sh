#!/bin/bash
set -e
echo "==== Build ASM + C firmware ===="
cd c_driver
make clean
make
cd ../rust_sandbox
echo "==== Build Rust sandbox ===="
cargo build --release --target armv7-unknown-linux-gnueabihf
echo "==== Build complete ===="
