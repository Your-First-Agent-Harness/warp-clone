# ADR-000:warpdotdev/warp 许可核验与技术路线

- 状态:已确认(2026-11-28,D0 门禁)
- 决策人:学习工作区维护者

## 背景

计划阶段无法联网,用户指认 `github.com/warpdotdev/warp` 已开源。D0 通过 GitHub API 实地核验。

## 核验证据(gh api,2026-11-28)

- 仓库:`warpdotdev/warp`,描述 "Warp is an agentic development environment, born out of the terminal."
- 主语言:Rust;star 66,164;`archived=false`;最近 push 2026-11-27(活跃)
- 许可证字段:`AGPL-3.0`(GNU Affero General Public License v3.0)
- 仓库内含双许可文件:`LICENSE-AGPL` 与 `LICENSE-MIT`
- README 原文要点:"Warp's UI framework (the `warpui_core` and `warpui` crates) are licensed under the MIT license. The rest of the code in this repository is licensed under the AGPL v3."
- 最新 release tag:`v0.2026.06.03.09.49.stable_00`
- 顶层为 Cargo workspace,`crates/` 下 60+ crate(含 warp_terminal、warp_core、warp_tui、command、ai、ai_types、mcp、ipc、persistence、settings、warp_harness_usage、warp_multi_agent_client、isolation_platform、secret_redaction 等)

## 决策

1. **路线:Track A(Rust/cargo)**。上游为 Rust 大型 workspace,与计划默认预案一致,废弃 Track B(TypeScript)。
2. **研究方式:完整源码研究 + 严格净室**。AGPL-3.0 是 OSI 认证开源许可,可以阅读、学习;但具强 copyleft:
   - termblock 自身代码采用 **AGPL-3.0** 发布;
   - 只记录行为、接口契约、数据形状,不复制上游代码(引用单段 ≤10 行且仅说明用途);
   - `warpui` / `warpui_core` 为 MIT,学习这两个 crate 可按 MIT 条款处理,仍不直接搬代码。
3. **研究 pin**:`v0.2026.06.03.09.49.stable_00`(release tag),不追踪浮动分支。
4. **MVP 裁剪**:仅 macOS;PTY + Block + OSC 133 + Ask/Plan/Agent 最小链路;砍自研 GPU 渲染(用 ratatui 替代)、Warp Drive 云端、worktree 多 agent、多平台。
5. 参照系:Wave Terminal(Apache-2.0)、Ghostty(MIT)、WezTerm(MIT);Zed(GPL-3.0)只借鉴思路,不引用代码。

## 后果

- termblock 若未来公开发布(含网络可访问的服务形态),按 AGPL-3.0 向使用者提供完整对应源码。
- 不得使用 Warp 商标、logo、产品名作为发布名;`termblock` 为唯一对外名称,`warp-clone` 仅是本地目录标签。
