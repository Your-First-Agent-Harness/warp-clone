# termblock v0.0.1 release checklist (D022)

本清单记录本地 release 产物的可复核边界。发布资产是按目标平台生成的 tarball；`dist/` 不进入源码提交。

- [x] `cargo build --release` 成功
- [x] release 二进制存在且为本机目标平台产物
- [x] `scripts/package-release.sh` 生成 tarball 与 SHA-256 sidecar
- [x] tarball 在全新临时目录解包
- [x] 解包后的二进制直接执行 `--selftest`，输出 `termblock selftest OK`
- [x] 产物仅包含二进制、README、LICENSE 和第三方声明
- [x] 构建、打包和验证输出保存到 `evidence/d022-build.txt` 与 `evidence/d022-package.txt`
- [x] 执行记录写入 `logs/d22.md`，净室交付记录写入 `docs/clean-room-log.md`

## 重复验收

在 `warp-clone/` 目录执行：

```bash
cargo build --release
OUT_DIR="$PWD/dist" ./scripts/package-release.sh
```

脚本每次都会重新构建，并在新的 `/tmp` 临时目录解包和执行；可通过 `OUT_DIR` 指定资产目录。当前资产名为 `termblock-0.0.1-aarch64-apple-darwin.tar.gz`。

## 发布边界

这是 macOS 本机构建的学习项目 release artifact，不是跨平台分发，也不代表上游 Warp 的实现或官方发布。真实发布前应在目标平台重新构建，并由发布者复核许可证与第三方声明。
