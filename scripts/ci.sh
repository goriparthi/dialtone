#!/bin/bash
# Everything CI runs, cheapest failure first. `make ci` on a laptop runs the same thing.
set -euo pipefail
cd "$(dirname "$0")/.."
step() { printf '\n\033[1;36m===\033[0m %s\n' "$*"; }

step "Toolchain"; cargo --version
step "No em or en dashes"
if grep -rnI $'\xe2\x80\x94\|\xe2\x80\x93' --exclude-dir=target --exclude-dir=dist --exclude-dir=.git .; then
    echo "em or en dash found; reword it" >&2; exit 1
fi
step "Format"; cargo fmt --all --check
step "Lint"; cargo clippy --workspace --all-targets -- -D warnings
step "Unit tests"; cargo test --workspace
echo "All checks passed"
