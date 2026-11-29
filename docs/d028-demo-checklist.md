# D028 文档定稿与 demo 彩排清单

状态：PASS（离线、可重复）

## 彩排步骤

- [x] 在仓库根目录执行 `./scripts/d028-demo.sh`。
- [x] `cargo run -- --selftest` 输出 `termblock selftest OK`。
- [x] 通过 stdin 执行 `/help`，确认帮助、快捷键和首次运行引导可见。
- [x] 执行无副作用的 `printf demo-d028`，确认 command/output Block 顺序和成功状态。
- [x] `/quit` 正常退出，脚本输出 `D028 demo rehearsal PASS`。

## 门禁

- [x] `cargo test`：全量测试通过，原始输出见 `evidence/d028-test.txt`。
- [x] `cargo fmt --all -- --check`：通过，原始输出见 `evidence/d028-fmt.txt`。
- [x] `cargo clippy --all-targets --all-features -- -D warnings`：通过，原始输出见 `evidence/d028-clippy.txt`。

## 演示边界

本 demo 使用本地二进制和离线 shell runner，不连接 LLM、不访问网络、不代表完整 Warp 兼容性。D027 的 15 轮 mock soak 仍是独立的回归证据；D028 只冻结文档、演示路径和 Rust clippy 门禁。
