# 研究笔记 03 - 渲染与 UI 框架（行为）

> 状态：已定稿（D023）。

## 结论

渲染层消费不可变 Block/Agent 状态，负责选择、滚动、流式 markdown 行、spinner 和工具状态的确定性表示；它不执行命令、不调用 LLM、不修改会话日志。输出量必须有上限或虚拟化，避免长会话把 UI 内存和响应时间绑定到历史总量。

## termblock 取舍

当前实现使用纯文本/纯状态 renderer，稳定处理空内容、换行、选择夹紧和视口边界；100,000 Block 测试只渲染 capped viewport。GPU retained-mode UI、复杂 markdown 排版和 ratatui 集成留在后续，不影响领域契约。

## 净室边界

仅记录可观察行为和数据流，不复制任何框架实现。UI crate 的许可证差异不改变 termblock 的净室策略；新增依赖须在发布前写入第三方声明并复核许可证。
