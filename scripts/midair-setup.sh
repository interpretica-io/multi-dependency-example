#!/usr/bin/env bash
# Installs the host tools the project's optional examples need.
set -e

missing=()
command -v riscv64-linux-gnu-as >/dev/null 2>&1 || missing+=(binutils-riscv64-linux-gnu)
command -v qemu-riscv64 >/dev/null 2>&1 || missing+=(qemu-user)

if [ "${#missing[@]}" -gt 0 ]; then
    apt-get update
    if ! apt-get install -y "${missing[@]}"; then
        echo "midair-setup: FAILED to install: ${missing[*]}" >&2
        exit 1
    fi
fi
