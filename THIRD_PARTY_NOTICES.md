# 第三方署名与研究来源

## 主要研究对象

- 名称:Warp(agentic development environment)
- 仓库:https://github.com/warpdotdev/warp
- 许可证:**GNU Affero General Public License v3.0(AGPL-3.0)**;例外:`warpui` 与 `warpui_core` 两个 crate 为 MIT(上游根目录 LICENSE-AGPL / LICENSE-MIT)
- 研究 pin:tag `v0.2026.06.03.09.49.stable_00`(D0 于 2026-11-28 核验)
- 关系:本项目为独立净室实现,未复制其源码;仅学习行为、接口契约与终端交互范式

## AGPL-3.0 合规要点

- 强 copyleft:termblock 自身以 AGPL-3.0 发布(见 LICENSE)。若未来通过网络提供服务,须向使用者提供完整对应源码。
- 不得使用 Warp 商标、logo、产品名;对外名称仅用 termblock,`warp-clone` 只是本地目录标签。
- MIT 的 warpui crate 可按 MIT 条款学习,但本项目仍统一按净室规则处理,不直接搬代码。

## 参照项目(行为对照,非代码来源)

| 项目 | 许可证 | 用途 |
|---|---|---|
| Wave Terminal(wavetermdev/waveterm) | Apache-2.0 | Block 式终端、Electron/xterm 方案对照 |
| Ghostty(ghostty-org/ghostty) | MIT | GPU 终端理念、shell integration 行为 |
| WezTerm(wez/wezterm) | MIT | 配置与 PTY 行为参照 |
| Zed(zed-industries/zed) | GPL-3.0 | 仅借鉴理念,不引用代码(避免 copyleft 传染) |

## 依赖 SBOM-lite

Day 1 骨架零外部依赖(仅 Rust std)。后续 portable-pty、ratatui、reqwest 等逐项登记。

| 依赖 | 版本 | 许可证 | 用途 | 引入日 |
|---|---|---|---|---|
| (暂无) | — | — | — | — |
