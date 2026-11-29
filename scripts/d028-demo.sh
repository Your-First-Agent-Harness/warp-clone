#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

printf '%s\n' '== D028 demo: selftest =='
selftest="$(cargo run --quiet -- --selftest)"
test "$selftest" = 'termblock selftest OK'
printf '%s\n' "$selftest"

printf '%s\n' '== D028 demo: help and approved shell command =='
printf '/help\nprintf demo-d028\n/quit\n' \
  | cargo run --quiet

printf '%s\n' 'D028 demo rehearsal PASS'
