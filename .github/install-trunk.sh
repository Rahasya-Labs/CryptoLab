#!/usr/bin/env bash
# Installs a fixed version of Trunk on a GitHub runner and checks the download.
set -euo pipefail
version=v0.22.3
sha256=755255661b7742c87dcf7f966d71c5b0b36cc45ab937305f3a5d297c46f5e797
file=trunk-x86_64-unknown-linux-gnu.tar.gz
cd "$RUNNER_TEMP"
curl -fsSLO "https://github.com/trunk-rs/trunk/releases/download/$version/$file"
echo "$sha256  $file" | sha256sum --check
mkdir -p bin
tar -xzf "$file" -C bin
echo "$PWD/bin" >> "$GITHUB_PATH"
