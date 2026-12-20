#!/bin/bash
set -e

# Arguments are passed to pytest only: cargo bench takes different flags.
echo "=== Python benchmarks (pytest-benchmark) ==="
uv run pytest bench/ --benchmark-only --benchmark-sort=mean "$@"

echo ""
echo "=== Rust benchmarks (criterion) ==="
cargo bench
