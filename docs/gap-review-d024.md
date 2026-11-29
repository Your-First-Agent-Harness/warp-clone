# D024：参照终端 gap review 与 MVP cut scope

- 状态：已冻结
- 日期：2026-11-30
- 项目：termblock（本地目录标签 `warp-clone`）
- 参照：Warp（主参照）、Ghostty、WezTerm、Wave、Zed

## 评审规则

本表比较**可观察的产品能力**，不是代码相似度或功能等价声明。参照终端只用于行为分诊；本项目仍遵守 `docs/architecture/adr-000-license-verification.md` 的净室规则，不复制实现、代码或内部协议。状态以当前仓库代码和 D024 门禁为准：`implemented` 表示 MVP 已有可离线复核的契约，不表示达到参照产品的成熟度。

## Gap 矩阵

| 能力 | 参照终端的方向 | termblock 当前状态 | MVP 决策 | 后续验收条件 |
|---|---|---|---|---|
| PTY 与 shell 生命周期 | Ghostty/WezTerm 强调完整、长期运行的原生终端体验；Warp 叠加 agent 会话 | 有受限 real runner、确定性 fake runner、退出/超时分类；不是完整 PTY 仿真 | **保留** macOS 优先的会话边界；不承诺跨平台或完整 VT 覆盖 | macOS 真 PTY、resize、信号和长会话 fixture |
| Block-first 命令/输出模型 | Warp 以命令块、输出块和可回看会话为核心 | `Command`/`Output`/`Agent` Block、顺序 ID、JSONL replay 已覆盖 | **MVP 核心**；Block 流是唯一事实来源 | 真实 PTY 与 OSC 133 连续会话验收 |
| OSC 133 shell integration | 现代终端用标记识别命令输入/输出边界 | 增量 A/B/C/D parser、ST/BEL、保守启发式回退和 fixture 已有 | **保留**；未知标记不改变边界，宁可降级 | 增加 zsh/bash 真实 shell fixture；不追求所有私有扩展 |
| 终端仿真与 GPU 渲染 | Ghostty/WezTerm 提供广泛 VT、性能和原生渲染；Warp 有完整 UI | 纯确定性文本视口、选择/滚动/256 行上限；无 GPU renderer、无完整 VT | **砍掉** 自研 GPU 与完整 VT；先保证 block/agent 可审计 | 若转向产品化，再单独 ADR、性能基线和平台验收 |
| LLM / NL→命令 | Warp/Wave 提供云端或模型驱动工作流 | BYO key 边界、注入 transport、offline mock、流式解析；live provider 未纳入默认门禁 | **保留** mock-first Ask 链路；live smoke 仅 gated，不阻塞离线 MVP | provider contract、超时/重试和人工触发 live smoke |
| Ask / Plan / Agent 审批 | Warp 以建议、计划、工具执行和确认形成 agent 工作流 | Ask y/e/n、Plan batch gate、shell/edit 审批、拒绝 fail-closed、ApprovalLedger | **保留** 最小安全链；禁止模型输出直达 shell | 15 轮 mock soak、交互式 UX 和真实 provider smoke |
| edit / diff 预览 | Agent 终端通常提供工作区编辑和变更审阅 | canonical cwd、唯一替换、非变更 diff preview、审批后写入 | **保留** 单文件确定性编辑；不做 patch 合并器 | 多文件 patch、冲突和 git 状态仍是后续范围 |
| 搜索与命令历史 | Warp/Wave/WezTerm 提供更强历史、搜索和导航 | Block literal search、命令历史、稳定顺序已实现 | **保留** 最小搜索；不扩展索引、模糊匹配或跨会话 UI | 大会话基准与交互 keybind 验收 |
| 会话恢复与持久化 | Warp/Wave 可提供更深的工作区/云同步体验 | 本地 JSONL append/replay、resume、损坏行号错误 | **保留** 本地单会话恢复；不做云同步/账号 | 崩溃恢复、锁与版本迁移验收 |
| 安全、脱敏与审计 | Agent 产品需控制命令注入、密钥泄漏和破坏性操作 | 命令拒绝控制语法、路径边界、secret redaction、审批台账 | **MVP 门禁**；安全失败必须可见且 fail-closed | fuzz/对抗套件、macOS sandbox 评估 |
| 多 tab / workspace / worktree | Wave、Zed、Warp 面向工作区和多 agent 协作 | 未实现；当前模型是单进程、单会话核心 | **明确砍掉**，多 tab 为 stretch；不伪装兼容 | 独立数据模型、隔离策略和恢复语义先于实现 |
| MCP / 外部工具生态 | 现代 agent 终端可接 MCP、插件或云服务 | 未实现 | **明确砍掉**；避免扩大安全和协议面 | 独立 threat model、审批 UI、协议 fixture |
| 云端能力与协作 | Warp Drive/Wave/Zed 等含同步、协作或产品服务 | 无网络服务、无账号、无云同步 | **明确砍掉**；BYO key 仍由用户控制 | 服务端架构、AGPL 网络交付审查和隐私评估 |
| 平台与发布 | Ghostty/WezTerm 追求多平台；Warp 有产品化安装 | macOS 本机 release、selftest、hash；无跨平台发布 | **MVP 限 macOS**；其他平台不声称支持 | 在每个目标平台独立构建并复核 fixture |

## MVP cut scope（冻结）

### 必须交付

1. macOS 优先的 shell/PTY 边界，以及 fake runner 可重复测试。
2. `Command`、`Output`、`Agent` Block 的有序流、渲染、搜索和本地 JSONL resume。
3. OSC 133 的保守解析与降级策略。
4. offline mock 的 NL→命令、Ask 审批、最小 Plan/Agent shell/edit 链路。
5. 路径/命令/密钥安全边界、ApprovalLedger 和可复核证据。
6. 本机 release、`--selftest` 和确定性 Rust 门禁。

### 本轮不做（不是已完成能力）

- 完整 VT/终端仿真、GPU renderer、原生 UI polish。
- 真实 provider 默认依赖、云端模型、Warp Drive、账号和同步。
- MCP、插件生态、多 tab、worktree、多 agent 协作。
- 跨平台 PTY、跨平台发布、与任何参照终端的兼容性承诺。
- 模糊搜索、复杂 patch 合并、团队/工作区权限模型。

## 退出标准与证据

D024 只冻结范围，不把未实现能力写成 roadmap 完成项。以下命令必须在 `warp-clone/` 执行并保存原始输出：

```text
cargo fmt -- --check  -> evidence/d024-fmt.txt
cargo test           -> evidence/d024-test.txt
cargo clippy -- -D warnings -> evidence/d024-clippy.txt
```

D024 的评审记录见 `logs/d24.md`；净室研究批次登记见 `docs/clean-room-log.md`。后续若要恢复任何 cut 项，必须更新本表、路线图和相应 ADR/验收证据。
