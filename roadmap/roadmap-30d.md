# termblock 30 天开发路线图(对标 warpdotdev/warp)

- 研究 pin:`warpdotdev/warp@v0.2026.06.03.09.49.stable_00`
- 许可:上游整体 **AGPL-3.0**,其中 `warpui` / `warpui_core` 两个 UI crate 为 MIT(见上游 LICENSE-AGPL / LICENSE-MIT);termblock 自身采用 AGPL-3.0
- D0 结论:仓库真实开源、Rust 实现、60+ crate、活跃(见 `docs/architecture/adr-000-license-verification.md`),锁定 **Track A:Rust/cargo**
- MVP 边界(仅 macOS):PTY 会话 + Block 输出模型 + OSC 133 shell integration + NL→命令(Ask 模式带审批)+ 最小 agent loop(shell/edit 带审批、diff 预览)+ 会话 resume + BYO key
- 明确砍掉:自研 GPU 渲染器、Warp Drive 云端、worktree 多 agent、多平台、多 tab(stretch)
- 周主题:W1 PTY+Block / W2 shell integration+渲染 / W3 LLM+agent+审批 / W4 硬化打包 / D29-30 e2e

| Day | 当日目标 | 上游阅读点(pin 版本,AGPL 只学行为不复制) | 交付物 | 验收命令 |
|---|---|---|---|---|
| D1 | Rust bin 骨架可运行 | `Cargo.toml` workspace、`crates/warp_cli/` 入口组织 | termblock bin,`--selftest` 打印 OK + 文本 hello Block | `cargo test && cargo run -- --selftest` |
| D2 | PTY 会话:spawn shell、读写、resize | `crates/warp_terminal/`、`crates/ipc/` 的职责划分 | portable-pty 封装模块 | 喂 `echo hello` 捕获输出的测试绿 |
| D3 | Block 数据模型(命令/输出/agent 三类) | `crates/command/`、`crates/warp_core/` | Block{id,kind,ts,text,status} | 模型单测绿 |
| D4 | shell integration:OSC 133 标记划界 | `crates/integration/`、`command-signatures-v2/` | 标记解析 + 行启发式回退 | fixture 驱动解析测试绿 |
| D5 | Block 存储:每会话 jsonl + 重放 | `crates/persistence/` 的持久化思路 | append/replay | 持久化测试绿 |
| D6 | 渲染:Block 列表/选中/滚动 | `crates/warp_tui/`;MIT 的 `warpui_core` 可放宽引用尺度 | ratatui 列表组件 | 无 panic 测试 + 手动检查清单 |
| D7 | checkpoint:可导航 Block 的交互 shell | 重读笔记 01/02 | 完整 shell 会话 | 手动演示入日志(周 checkpoint) |
| D8 | 配置与 BYO key(统一 HARNESS_* 变量) | `crates/settings/`、`crates/ai/src/paths.rs` | config.toml 加载 | 配置测试绿 |
| D9 | LLM 流式客户端与 NL→单命令 prompt | `crates/ai/(llm_provider、llm_id)`、`ai_types/` | reqwest SSE 客户端 | mock 服务测试 + LIVE 冒烟(gated) |
| D10 | Ask 模式:命令审批卡 y/e/n | Warp Agent 审批交互(公开文档+行为) | 审批交互状态机 | mock 交互测试绿 |
| D11 | agent loop:shell/edit 工具多回合 | `crates/warp_harness_usage/`、`warp_multi_agent_client/` | 工具协议 + loop | 脚本化 mock 多步测试绿 |
| D12 | shell 工具:执行、超时、输出入 Block | 自研(对照上游行为) | 工具执行器 | 测试绿 |
| D13 | edit 工具 + diff 生成与预览 Block | `crates/editor/` 行为、审批 diff 交互 | 补丁 + diff 渲染 | golden 测试绿 |
| D14 | 审批策略 + Plan 模式(先计划后批量执行) | Warp Ask/Plan/Agent 三模式公开资料 | 策略引擎 | 策略表测试绿(周 checkpoint) |
| D15 | 会话 resume(从 Block 日志重建) | `crates/persistence/` 重放语义 | resume 流程 | 重启恢复测试绿 |
| D16 | agent Block 渲染:流式 markdown/spinner/工具态 | `crates/markdown_parser/`、warp_tui 行为 | TUI 组件 | 手动清单入日志 |
| D17 | Block 搜索与命令历史 | `crates/warp_search_core/`、`warp_ripgrep/` | 子串检索 | 检索测试绿 |
| D18 | 故障面:API 失败、PTY 死亡、shell 退出 | `crates/warp_errors/` 的错误分类思路 | 容错与重试 | 故障注入绿 |
| D19 | 安全:注入面、edit 限 cwd、密钥脱敏 | `crates/secret_redaction/`、`isolation_platform/` | 对抗测试组 | 对抗套件绿 |
| D20 | macOS 专项:登录 shell PATH、SIGWINCH、信号 | `crates/warp_terminal/` 平台层 | 平台层 | 手动 mac 检查清单 |
| D21 | 性能:大输出虚拟滚动与背压 | warpui 的 retained-mode 理念(仅理念) | 虚拟化 | 10 万行输出测试不卡死 |
| D22 | 打包:本地 release 产物 | `crates/app-installation-detection/`(参考发布组织) | cargo release 产物 | 产物在新终端可运行 |
| D23 | 文档 + ADR + 行为研究笔记定稿 | 全部笔记 | 文档包 | 文档完整性清单全过 |
| D24 | 冻结;与参照终端行为对照 gap 分诊 | 笔记 05(Wave/Ghostty 对照) | gap 文档与裁剪确认 | 评审记录入日志 |
| D25 | 测试加固(PTY 测试全 fixture 化) | — | 稳定套件 | 连跑 3 次全绿 |
| D26 | UX 抛光:keybind、help、首跑引导 | warp_onboarding 行为(参考) | 交互收尾 | 手动脚本验收 |
| D27 | soak:长会话 + 15 轮 agent mock 任务 | — | 浸泡测试 | 报告入日志 |
| D28 | 文档定稿 + demo 彩排;clippy 门禁 | — | 演示脚本 | `cargo clippy -- -D warnings` 绿 |
| D29 | 临时 git 仓库 e2e(NL 任务→diff 审批→测试→提交) | shared/e2e/README.md | e2e 脚本 | 通用夹具验收全过(mock + LIVE 一次) |
| D30 | 复盘、tag v0.1.0、120 天总复盘 | — | 总 retrospective | tag + 百天总结 |

## 预定义裁剪清单(落后时按序砍)
1. D17 搜索/历史(保留 Block 滚动)
2. D21 虚拟滚动(设输出上限)
3. Plan 模式(D14 只保留 Ask)
4. 多 tab、MCP 接入(整体 stretch)

## 许可特别提醒
- 上游 AGPL-3.0 具强 copyleft:termblock 若发布(含网络服务)必须以 AGPL-3.0 开源衍生作品。
- `warpui` / `warpui_core` 为 MIT,学习这两个 crate 时可按 MIT 条款处理,但其余 crate 一律按 AGPL 净室规则:只记录行为与接口,不复制代码。
