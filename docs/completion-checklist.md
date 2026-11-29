# D023 完成清单与证据索引

## 文档与架构

- [x] PTY、Block、shell integration、persistence/resume 边界已记录
- [x] LLM、Ask/Plan/Agent、审批台账和故障语义已记录
- [x] 命令、路径、密钥脱敏与 fail-closed 规则已记录
- [x] 本机 release、hash、fresh-temp selftest 边界已记录
- [x] ADR-001 固化运行时架构和后果
- [x] 研究笔记 01–05 从占位骨架定稿
- [x] 净室台账与第三方声明可追溯

## 自动化门禁

- [x] `cargo fmt -- --check` → `evidence/d023-fmt.txt`
- [x] `cargo test` → `evidence/d023-test.txt`
- [x] `cargo clippy -- -D warnings` → `evidence/d023-clippy.txt`

## 证据规则

证据文件保存命令原始输出；失败命令也必须保留，不能用手工摘要替代。发布证据沿用 `evidence/d022-*`，本轮只补文档冻结和三项 Rust 门禁。

## 未完成/明确不声称

真实跨平台 PTY、live LLM、GPU UI、云端能力、MCP、多 tab 和跨平台发布不属于本轮完成项。它们必须在后续路线图任务中单独验收。
