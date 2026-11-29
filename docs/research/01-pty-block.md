# 研究笔记 01 - PTY 会话与 Block 模型

> 状态：已定稿（D023）；净室记录行为与接口契约，不复制上游实现。

## 元信息
- 参照：Warp `warp_terminal`/`warp_core` 的职责边界；pin 见 ADR-000。
- 本项目：`src/shell.rs`, `src/platform.rs`, `src/block.rs`, `src/session.rs`, `src/persistence.rs`。
- 净室批次：D023。

## 1. 模块地图

| 模块 | 职责 | 边界 |
|---|---|---|
| runner/platform | 启动 shell、捕获输出、超时和终止策略 | 不产生 UI 细节 |
| shell integration | 解析 OSC 133，识别 prompt/command/output 生命周期 | 不执行命令 |
| Block | `Command`/`Output`/`Agent` 与状态、时间、文本 | 可序列化、稳定顺序 |
| persistence/session | JSONL append/replay、resume、下一个 block id | 不依赖渲染 |

## 2. 关键抽象与数据流

命令先经安全边界，再交给 runner；输出进入 OSC 解析器和 Block 构建器；Block 追加到 JSONL，同时供视图、搜索和 Agent 上下文读取。真实 PTY 的平台差异由 runner/platform 隔离，fake runner 覆盖确定性测试。

## 3. 错误与边界

- OSC 标记可跨 chunk，parser 必须保留未完成序列；结束时 flush 普通文本。
- 无 integration 时仅采用保守行启发式，不猜测复杂 shell 语义。
- 超时/PTY 死亡归类为可重试的瞬态故障；确定性非零退出原样记录，不自动重试。
- replay 按行报告损坏位置；恢复不修改历史记录。

## 4. 裁剪决策

| 能力 | 决定 | termblock 设计 |
|---|---|---|
| 原生多平台 PTY | 砍 | MVP 仅 macOS，保留 portable policy 接口 |
| OSC 133 | 保留 | 流式 parser + fixture |
| 复杂终端渲染 | 替代 | 纯 Block/render 模型，后续可接 ratatui |
| 云端会话能力 | 砍 | 本地 JSONL resume |

## 5. 证据

`cargo test` 覆盖 Block 生命周期、OSC 133 fixture、shell 输出/超时、JSONL replay 和 session resume。

## 6. 开放问题

真实 macOS PTY resize/SIGWINCH 仍是平台验收项；不在当前离线契约中伪装为已完成。
