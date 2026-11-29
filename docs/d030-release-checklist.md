# D030 termblock v0.0.1 release checklist

本清单记录最终 release candidate 的本地可复核边界。仅提交源码、文档和证据；`dist/` 产物保持未跟踪并不进入提交。

- [x] `cargo test` 全量测试通过（45 个单元测试、9 个集成/fixture/soak 测试）
- [x] `cargo fmt --all -- --check` 通过
- [x] `cargo clippy --all-targets --all-features -- -D warnings` 通过
- [x] `scripts/package-release.sh` 从干净 `dist/` 生成 tarball 与 SHA-256 sidecar
- [x] tarball 在全新临时目录解包
- [x] 解包后的二进制直接执行 `--selftest`，输出 `termblock selftest OK`
- [x] 解包内容仅包含二进制、README、LICENSE 和第三方声明
- [x] 原始命令输出保存至 `evidence/d030-test.txt`、`evidence/d030-fmt.txt`、`evidence/d030-clippy.txt`、`evidence/d030-package.txt`
- [x] 复盘、执行日志、证据索引和净室台账已更新
- [ ] tag、push、merge：明确留给发布者，本任务不执行

## 可复查命令

在 `warp-clone/` 目录执行：

```bash
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
rm -rf dist && mkdir dist
OUT_DIR="$PWD/dist" ./scripts/package-release.sh
```

本次产物为 `termblock-0.0.1-aarch64-apple-darwin.tar.gz`，SHA-256 为：
`cf84fc40bf9bfa42e088d4e079f7c82a5ee024242ab155440d6f3d5bcb1d6e41`。

## 发布边界

这是 macOS 本机构建的学习项目 release artifact，不是跨平台分发，也不代表上游 Warp 的实现或官方发布。正式发布前应由发布者确认版本策略、许可证声明、目标平台构建和是否创建 tag。
