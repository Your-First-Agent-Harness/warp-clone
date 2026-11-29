# 研究笔记 05 - 开源参照终端对照

> 状态：已定稿（D023）。参照只用于行为分诊，不复制代码。

## 对照结论

- **Warp**：Block-first、agent/命令结合；termblock 只采用公开可观察的 Block、审批和会话行为，许可证与净室约束见 ADR-000。
- **Ghostty**：强调原生终端正确性和平台体验；termblock 保留 PTY/OSC 事件边界，但不承诺其完整终端仿真覆盖。
- **WezTerm**：跨平台与可配置性较强；termblock 明确 macOS-only、配置面最小化。
- **Wave/Zed 等**：提供产品化和编辑器化方向参考；不纳入 MVP，也不引入其代码或协议实现。

## 当前 gap 分诊

| 能力 | 当前状态 | 处理 |
|---|---|---|
| PTY/命令/输出 Block | 已实现契约与 fake/real runner | macOS 原生 resize 留平台验收 |
| OSC 133 | 已实现增量 parser 与回退 | 增补更多 shell fixture |
| LLM/审批/Agent | 已实现 offline mock 链路 | provider live smoke gated |
| 安全/脱敏/审计 | 已实现命令、路径、密钥边界 | 后续做 fuzz/对抗套件 |
| 渲染 | 确定性纯模型、视口上限 | ratatui/UX polish 后续 |
| 发布 | 本机 tarball、自检、hash | 目标平台分别构建 |

## 研究边界

本项目不声称与任何参照终端功能等价。每一项未来扩展都须注明来源、行为目标、许可证和证据路径；禁止把参照实现粘贴到仓库或 LLM 提示中。
