# 研究笔记 02 - Shell integration 与命令划界

> 状态：已定稿（D023）。

## 结论

termblock 将 shell integration 视为事件协议而非 shell 专属实现：输入是可能被拆分的终端字节流，输出是 `PromptStart`、`CommandStart`、`Output`、`CommandEnd` 等领域事件。OSC 133 的 A/B/C/D 标记用于稳定划界；BEL 和 ST 终止形式都必须支持，未完成序列在下一 chunk 继续解析。

## 本项目实现

- `src/shell_integration.rs`：增量 parser、payload 提取、finish flush、fixture 测试。
- `src/shell.rs`：将事件映射到 Command/Output Block；没有标记时使用保守行启发式。
- `src/block.rs`：保存状态、文本和顺序，供 persistence/render/search 共用。

## 边界与裁剪

不复制任何上游 shell hook 或解析代码；不承诺覆盖所有私有序列。缺失 integration 时宁可保留普通输出，也不把任意输出误标为命令。后续如增加 bash/zsh/fish 安装器，应单独设计可撤销的用户配置变更。

## 证据

`tests/fixtures/osc133-basic.txt`、shell integration 单测和 `evidence/d023-test.txt` 是当前可复核证据。
