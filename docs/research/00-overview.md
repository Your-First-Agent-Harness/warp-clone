# 研究笔记 00 - 总览:warpdotdev/warp

## 元信息
- 上游:`github.com/warpdotdev/warp`,**AGPL-3.0**(例外:`warpui`、`warpui_core` 两个 crate 为 MIT)
- D0(2026-11-28)核验:Rust、star 66,164、活跃(前日有 push);研究 pin:`v0.2026.06.03.09.49.stable_00`
- 许可结论与路线见 `../architecture/adr-000-license-verification.md`
- 净室批次:B0(D0 结构核验,仅读目录树与 README,未读实现)

## 1. crate 地图(D0 实测 60+ crate,列出与 termblock MVP 相关者)

| crate | 职责(据命名与 README,待精读修正) | termblock 对应 |
|---|---|---|
| `warp_terminal` | 终端会话、PTY、平台层 | D2/D20 主要研究对象 |
| `warp_core` | 核心领域模型与应用逻辑 | D3 Block 模型 |
| `command` | 命令抽象与执行 | D3/D12 |
| `integration` + 根目录 `command-signatures-v2/` | shell integration、命令划界信号 | D4 OSC 133 |
| `warp_tui` | TUI 组件层 | D6/D16 行为参考 |
| `warpui` / `warpui_core`(MIT) | retained-mode UI 框架 | D6/D21 理念参考(不复制) |
| `ai`、`ai_types` | LLM provider、模型 ID、凭证、文档/markdown 处理 | D9 |
| `warp_harness_usage`、`warp_multi_agent_client` | agent 调用与多 agent 客户端 | D11 |
| `mcp`、`jsonrpc`、`ipc` | 协议与进程通信 | stretch |
| `persistence` | 会话/状态持久化 | D5/D15 |
| `settings`、`settings_value` | 配置体系 | D8 |
| `warp_cli` | CLI 入口组织 | D1 骨架参考 |
| `warp_completer`、`fuzzy_match`、`warp_search_core`、`warp_ripgrep` | 补全与搜索 | D17 |
| `secret_redaction` | 密钥脱敏 | D19 |
| `isolation_platform` | 隔离/沙箱能力 | D19 设计参考 |
| `markdown_parser` | agent 输出渲染 | D16 |
| `editor`、`lsp`、`computer_use`、`vim`、`voice_input` 等 | 大型 IDE 化能力 | 裁剪,不研究 |

## 2. 已知行为模型(来自 README/公开文档,需在读码中校正)

- **Block**:一条命令及其输出构成一个 UI 单元,靠 shell integration 标记划分边界,携带 cwd、exit code、时间戳
- **Agent 三模式**:Ask(问答/给命令)、Plan(只出计划)、Agent(带审批执行:shell 命令弹审批、文件编辑给 diff 接受)
- BYO key;Privacy Mode 下对话不保留;agent 上下文含 cwd、git 状态、选中文本

## 3. MVP 裁剪(对接 termblock)

保留(macOS):PTY 会话、Block 模型、OSC 133 划界(含行启发式回退)、jsonl 会话、Ask 审批、shell/edit agent loop、diff 预览、resume、BYO key、ratatui 渲染。
砍:GPU 自研渲染、Warp Drive 云、worktree 多 agent、多平台、多 tab(stretch)、语音、notebook、浏览器/computer use。

## 4. 阅读顺序(对应路线图)

D1 warp_cli/工作区 → D2 warp_terminal → D3 command/warp_core → D4 integration → D5 persistence → D6 warp_tui/warpui(理念) → D9 ai/ai_types → D11 warp_harness_usage → D17 搜索系列 → D19 secret_redaction/isolation_platform。

## 5. 开放问题
- PTY 后端在 macOS 的具体 crate 选择与 resize 事件流(D2 读码确认;termblock 先用 portable-pty)
- OSC 133 之外的私有标记序列有哪些、无 integration shell 时的回退算法(D4 行为实验)
- AGPL 要求的"网络服务提供源码"义务对纯本地学习项目的实际影响(结论:本地学习不触发,发布时再合规评审)
