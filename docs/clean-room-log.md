# 净室台账 - termblock

规则见 shared/conventions.md §1。上游为 AGPL-3.0,净室要求最严格:只记录行为与接口,不复制代码。

| 批次 | 日期 | 阅读的上游 pin 路径 | 产出模块 | 是否复制代码 | AI 提示是否含上游源码 | 备注 |
|---|---|---|---|---|---|---|
| D009 | 2026-12-05 | 路线图 D9 的 LLM 流式与 NL→命令行为目标；统一 chat/SSE mock-first 约定 | src/llm.rs、离线 mock、prompt/response parser | 否 | 否 | 注入式 transport；chunk 顺序、错误与多行响应测试；零网络 |
| D008 | 2026-12-04 | 路线图 D8 的配置与 BYO key 行为目标；统一 HARNESS_* 约定 | src/config.rs、config.toml/env 测试、脱敏 Debug | 否 | 否 | 文件配置 + 环境覆盖；API key Debug 脱敏；无网络验收 |
| D007 | 2026-12-03 | 路线图 D7 的交互 shell checkpoint 与本仓库 Block/render 模型 | src/shell.rs、fake runner 测试、CLI 行式 shell | 否 | 否 | 一次性 shell runner；命令/输出 Block；不引入 PTY |
| D006 | 2026-12-02 | 路线图 D6 的 Block 列表/选中/滚动行为目标与本仓库 Block 模型 | src/render.rs、确定性渲染测试 | 否 | 否 | 终端无关的纯文本视口模型；选择与滚动边界夹紧 |
| D005 | 2026-11-29 | 路线图 D5 的 JSONL append/replay 行为目标与本仓库 Block 模型 | src/persistence.rs、serde derives、确定性 JSONL 测试 | 否 | 否 | 每行一个 Block；追加 flush；损坏记录按行号报错 |
| D004 | 2026-12-01 | 本仓库 shell integration 研究笔记与公开 OSC 133 行为定义 | src/shell_integration.rs、OSC 133 fixture 测试 | 否 | 否 | 流式 OSC 133 A/B/C/D 解析与保守行启发式回退 |
| B0 | 2026-11-28 | 仅仓库树、LICENSE 与 README | ADR-000、docs/research/00-overview.md | 否 | 否 | D0 许可核验,确认 AGPL-3.0 + warpui MIT 双许可 |
| B9 | 2026-11-29 | Ask/Plan/Agent 审批行为笔记 | src/approval.rs、logs/d10.md | 否 | 否 | y/e/n fail-closed 状态机独立设计 |
| D012 | 2026-11-30 | shell 工具行为目标：超时、输出捕获/截断、退出码与 Agent Block 集成 | src/shell.rs、src/agent.rs、evidence/d012-* | 否 | 否 | 注入式 fake runner 与 Unix real runner；命令和结果统一进入 Block 流；离线验收 |
| D013 | 2026-12-01 | edit 工具行为目标：cwd 边界、唯一替换、diff 预览 Block | src/edit.rs、evidence/d013-* | 否 | 否 | canonical cwd boundary；唯一匹配 fail-closed；确定性 unified diff；preview 不变更文件 |
| D016 | 2026-12-02 | agent Block 流式 markdown、spinner、工具态行为目标 | src/render.rs、logs/d16.md、evidence/d016-* | 否 | 否 | 纯状态模型；markdown 增量保留原文；spinner 显式 tick；工具状态按名称稳定更新。 |
| D017 | 2026-12-03 | Block 与命令历史的字面子串搜索行为目标 | src/search.rs、src/shell.rs、evidence/d017-* | 否 | 否 | 结果按 JSONL/session 顺序；大小写敏感；命令历史仅匹配 Command Block；API 与日志搜索一致。 |
| D021 | 2026-12-04 | 路线图 D21 虚拟滚动与输出上限行为目标 | src/render.rs、src/shell.rs、evidence/d021-* | 否 | 否 | 借用 Block 切片避免全量 clone；视口硬上限 256 行；100k Block 确定性测试。 |
| D022 | 2026-12-05 | 路线图 D22 本地 release 产物与安装边界 | scripts/package-release.sh、docs/release-checklist.md、logs/d22.md、evidence/d022-* | 否 | 否 | cargo build --release；按本机 target 打包；全新临时目录解包并执行 --selftest；未复制上游代码。 |
| D024 | 2026-11-30 | Warp、Ghostty、WezTerm、Wave、Zed 的公开可观察终端/agent 能力，用于 gap 分诊与 MVP cut scope | docs/gap-review-d024.md、logs/d24.md、evidence/d024-* | 否 | 否 | 仅记录行为目标、能力差距和取舍；冻结 macOS-only、mock-first MVP；未复制代码、内部协议或源码到提示。 |
| D025 | 2026-12-06 | 路线图 D25 的 PTY 命令/输出 fixture 稳定性目标 | tests/pty_fixtures.rs、tests/fixtures/pty/*、logs/d25.md、evidence/d025-* | 否 | 否 | fixture 命令与输出、三次 suite 连跑、临时测试目录冲突硬化；本地 shell、无网络。 |
| D026 | 2026-12-07 | 路线图 D26 的 CLI help/keybind/first-run 可观察行为目标 | src/cli.rs、src/main.rs、logs/d26.md、evidence/d026-* | 否 | 否 | 纯函数稳定文案；`/help`、`/keys`、`/quit` 和 Ctrl-D/Ctrl-L/Enter 引导；help/test/fmt/clippy 证据无主机数据。 |
| D028 | 2026-12-08 | 路线图 D28 的文档、demo 彩排与 Rust clippy 门禁；不新增上游研究 | scripts/d028-demo.sh、docs/d028-*.md、logs/d28.md、evidence/d028-* | 否 | 否 | 本地离线 selftest/help/shell 彩排；cargo test、fmt、clippy 全部通过；未复制代码。 |
| D030 | 2026-12-09 | 本轮仅复核既有行为目标、项目脚本和本地 release 门禁；无新增上游源码阅读 | docs/d030-*.md、logs/d30.md、evidence/d030-* | 否 | 否 | final release：test/fmt/clippy、fresh extraction 和 selftest 全部通过；未执行 tag/push/merge。 |
