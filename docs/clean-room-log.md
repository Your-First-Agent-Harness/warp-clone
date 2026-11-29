# 净室台账 - termblock

规则见 shared/conventions.md §1。上游为 AGPL-3.0,净室要求最严格:只记录行为与接口,不复制代码。

| 批次 | 日期 | 阅读的上游 pin 路径 | 产出模块 | 是否复制代码 | AI 提示是否含上游源码 | 备注 |
|---|---|---|---|---|---|---|
| D004 | 2026-12-01 | 本仓库 shell integration 研究笔记与公开 OSC 133 行为定义 | src/shell_integration.rs、OSC 133 fixture 测试 | 否 | 否 | 流式 OSC 133 A/B/C/D 解析与保守行启发式回退 |
| B0 | 2026-11-28 | 仅仓库树、LICENSE 与 README(warpdotdev/warp@v0.2026.06.03) | ADR-000、docs/research/00-overview.md | 否 | 否 | D0 许可核验,确认 AGPL-3.0 + warpui MIT 双许可 |
