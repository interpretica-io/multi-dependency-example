#!/usr/bin/env bash
# Runs the arm64 hello binary under qemu-aarch64 and prints its output.
set -eu
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN="${1:-$DIR/build/hello_arm64}"
if ! command -v qemu-aarch64 >/dev/null 2>&1; then
    echo "arm64 example not run: qemu-aarch64 not found (install qemu-user)" >&2
    exit 0
fi
if [ ! -x "$BIN" ]; then
    echo "arm64 example not run: $BIN not built (make -C src/arm64)" >&2
    exit 0
fi
exec qemu-aarch64 "$BIN"
