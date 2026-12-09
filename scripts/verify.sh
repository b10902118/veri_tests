#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
# Keep feature selection identical for the dependency and its caller.
# Verify the std/alloc configuration by default. Borrowed-only verification
# currently hits Verus's cfg-dependent enum-helper expansion limitation.
feature_args=(--cfg 'feature="std"' --cfg 'feature="alloc"')

if [[ "${1:-}" == -h || "${1:-}" == --help ]]; then
    echo 'Usage: scripts/verify.sh [VERUS_ARGS...]'
    echo 'Features default to std and alloc. Extra arguments go to the packet-buffer Verus run.'
    exit 0
fi

# A fresh artifact directory ensures the imported metadata comes from this run.
artifact_dir="$(mktemp -d "${TMPDIR:-/tmp}/packet-buffer-verus.XXXXXX")"
trap 'rm -rf "$artifact_dir"' EXIT

echo 'Verifying managed'
verus -A warnings --crate-name managed --crate-type lib --edition=2015 \
    third_party/managed/src/lib.rs "${feature_args[@]}" \
    --compile --export "$artifact_dir/managed.vir" \
    -o "$artifact_dir/libmanaged.rlib"

echo 'Verifying packet-buffer against managed from this run'
verus -A warnings --crate-name smoltcp_packet_buffer_verification \
    --crate-type lib --edition=2024 src/lib.rs "${feature_args[@]}" \
    --extern "managed=$artifact_dir/libmanaged.rlib" \
    --import "managed=$artifact_dir/managed.vir" \
    -L "dependency=$artifact_dir" "$@"
