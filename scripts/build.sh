#!/usr/bin/env bash
# Reproducible build: tests everything and produces artifacts/workspaces-<version>.zip.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "==> Rust core: tests"
cargo test -p workspaces-core
wasm-pack test --node crates/core

echo "==> Rust core: WebAssembly package"
wasm-pack build crates/core --target web --release --out-dir ../../extension/src/core-pkg --no-pack

echo "==> Extension: install, test, build"
pnpm -C extension install --frozen-lockfile
pnpm -C extension test
pnpm -C extension build

echo "==> Extension: lint and package"
pnpm -C extension exec web-ext lint -s dist
mkdir -p artifacts
pnpm -C extension exec web-ext build -s dist -a ../artifacts --overwrite-dest

ls -la artifacts
