#!/bin/bash
set -e

echo "=== Python tests ==="
uv run pytest --cov=src-python --cov-report=html --cov-report=term "$@"

echo ""
echo "=== Rust tests ==="
cargo test
