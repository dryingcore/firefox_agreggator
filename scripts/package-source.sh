#!/usr/bin/env bash
# Source archive for AMO review (the add-on ships compiled WebAssembly and bundled JS).
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p artifacts
git archive --format=zip HEAD -o artifacts/source.zip
echo "artifacts/source.zip"
