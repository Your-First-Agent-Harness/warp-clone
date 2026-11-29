# D030 最终发布证据索引

- `evidence/d030-test.txt`：`cargo test` 全量测试原始输出，45 个单元测试及集成/fixture/soak 测试通过。
- `evidence/d030-fmt.txt`：`cargo fmt --all -- --check` 原始输出。
- `evidence/d030-clippy.txt`：`cargo clippy --all-targets --all-features -- -D warnings` 原始输出。
- `evidence/d030-package.txt`：release 构建、tarball、SHA-256、fresh extraction 文件清单及 `--selftest` 输出。

## 复查结论

PASS。产物为本机 `aarch64-apple-darwin` 构建；验证范围不扩展到其他平台、live provider 或官方 Warp 兼容性。tag、push、merge 未执行。
