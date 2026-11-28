# termblock(warp-clone)

学习标签目录 `warp-clone`,对外代号 **termblock**:用 Rust 从零净室实现的 Block 式智能终端,对标 [`warpdotdev/warp`](https://github.com/warpdotdev/warp)。

> 许可核验结论见 [ADR-000](docs/architecture/adr-000-license-verification.md):上游整体为 **AGPL-3.0**,其中 `warpui`/`warpui_core` 两个 crate 为 MIT。研究 pin `v0.2026.06.03.09.49.stable_00`。termblock 自身以 AGPL-3.0 发布,严格净室:只学行为与接口,不复制代码。

## MVP 范围(仅 macOS)

PTY 会话 + Block 输出模型(命令/输出/agent 三类单元)+ OSC 133 shell integration + NL→命令(Ask 模式带审批)+ 最小 agent loop(shell/edit 带审批、diff 预览)+ 会话 resume + BYO key。砍掉自研 GPU 渲染(ratatui 替代)、云端能力、多平台。

## 快速开始(Day 1 骨架)

```bash
cargo test
cargo run -- --selftest
cargo run -- hello
```

需要真实模型时使用根目录 `.env.example` 的 `HARNESS_*` 变量;默认测试全部离线 mock。Day 1 骨架仅用 Rust 标准库。

## 导航

- [30 天路线图](roadmap/roadmap-30d.md)
- [研究笔记 00 总览](docs/research/00-overview.md) · [ADR-000 许可核验](docs/architecture/adr-000-license-verification.md)
- [第三方署名](THIRD_PARTY_NOTICES.md) · [净室台账](docs/clean-room-log.md)
- 共用约定见仓库根 `shared/conventions.md`
