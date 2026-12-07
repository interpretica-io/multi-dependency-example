#!/usr/bin/env bash
# Project run helper.
#   ./scripts/run.sh arm64    run the arm64 assembly example under qemu
set -eu
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
case "${1:-}" in
    arm64) exec "$ROOT/src/arm64/run.sh" ;;
    *) echo "usage: $0 arm64" >&2; exit 2 ;;
esac
