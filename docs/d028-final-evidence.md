# D028 最终证据索引

- 目标：完成 termblock 文档定稿、demo 彩排，并以 Rust 三项门禁收尾。
- 结果：PASS；本轮未修改运行时代码。

| 证据 | 命令/内容 |
|---|---|
| `evidence/d028-test.txt` | `cargo test` 全量测试原始输出 |
| `evidence/d028-fmt.txt` | `cargo fmt --all -- --check` 原始输出 |
| `evidence/d028-clippy.txt` | `cargo clippy --all-targets --all-features -- -D warnings` 原始输出 |
| `evidence/d028-demo.txt` | `scripts/d028-demo.sh` 的 selftest、help、shell Block 彩排输出 |

## 可复查命令

```bash
cd warp-clone
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
./scripts/d028-demo.sh
```

所有检查均为本地离线检查。demo 只验证已实现的 selftest、CLI 引导和无副作用命令回显，不声称 live provider、完整 PTY、跨平台或上游兼容性。
