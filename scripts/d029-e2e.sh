#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"
mkdir -p evidence logs

cargo test --test d029_warp_clone_e2e -- --nocapture | tee evidence/d029-e2e.txt
cargo fmt --all -- --check | tee evidence/d029-fmt.txt
cargo clippy --all-targets --all-features -- -D warnings | tee evidence/d029-clippy.txt

cat > logs/d29.md <<'EOF'
# D029 warp-clone temporary git repo e2e

- Flow: fixed NL task -> approval -> edit/diff preview -> staged diff check -> commit.
- Test: `tests/d029_warp_clone_e2e.rs` uses `AgentLoop`, `EditTool`, `BlockLog`, and `ProcessRunner`.
- Evidence: `evidence/d029-e2e.txt`, `evidence/d029-fmt.txt`, `evidence/d029-clippy.txt`.
- Determinism: fixed task, replacement, approval responses, git identity, ledger count, and clean-worktree assertion.
EOF
printf '%s\n' 'D029 warp-clone e2e PASS'
