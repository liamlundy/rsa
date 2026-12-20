#!/bin/bash
set -e

uv run ruff format --check .
uv run ruff check .
cargo fmt --check
cargo clippy --all-targets -- -D warnings
