#!/usr/bin/env bash
# Builds the dedicated server for both kinds of Mac into one program, server/hearthmoor-server.
set -euo pipefail

halves=()
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    rustup target add "$target"
    cargo build --release --locked --target "$target" -p hm-server --bin hearthmoor-server
    halves+=("target/$target/release/hearthmoor-server")
done
mkdir -p server
lipo -create -output server/hearthmoor-server "${halves[@]}"
lipo -info server/hearthmoor-server
# Apple silicon refuses unsigned programs.
codesign --force --sign - server/hearthmoor-server
