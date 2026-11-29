# 研究笔记 04 - Agent 模式与 AI 链路

> 状态：已定稿（D023）；所有执行均为本地、显式审批、可审计。

## 模式契约

| 模式 | 输出 | 执行权限 |
|---|---|---|
| Ask | LLM 建议的命令/解释 | 需 y/e/n 审批后才可执行 |
| Plan | 有序步骤与风险 | 计划整体需显式批准，未批准不触发 runner |
| Agent | shell/edit 多回合动作 | 每项动作记录审批、结果和 Block |

## 数据流

配置/BYO key → 注入式 LLM transport → 有序 chunks → 响应解析 → 用户可见 Agent Block。若产生命令，先经过 `validate_command`；shell 执行或 edit 预览后，结果进入 Block 和 `ApprovalLedger`。LLM 失败、PTY 失败和非零退出分别分类，只有瞬态边界错误可有限重试。

## 关键安全规则

无效输入、拒绝、空命令、未批准计划和不唯一编辑均 fail closed。编辑先生成确定性 unified diff，preview 不改变文件。Debug、日志和 evidence 不得泄露 key/token。

## 裁剪决策

保留 Ask/Plan/Agent 的最小本地语义；砍掉云端编排、worktree 多 Agent、自动后台执行、MCP 和 computer-use。真实 provider 冒烟测试必须显式 gated，默认测试全部 offline mock。

## 证据

`src/llm.rs`, `src/agent.rs`, `src/approval.rs`, `src/edit.rs`, `src/security.rs` 的单测与 `evidence/d023-test.txt`、`evidence/d023-clippy.txt`。
