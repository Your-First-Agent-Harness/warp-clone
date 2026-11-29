# ADR-001: termblock 运行时与安全边界

- 状态：已接受（D023 文档冻结）
- 日期：2026-11-29
- 范围：PTY/终端会话、Block、LLM、Agent、安全、发布

## 背景

termblock 是 macOS 优先的净室学习实现。需要把已经落地的模块边界固定下来，避免把 PTY、模型调用、工具执行和 UI 状态混成不可审计的隐式流程。

## 决策

1. **会话是 Block 流的唯一事实来源。** Shell 命令、输出、Agent 提示和工具结果都进入有序 Block；JSONL append/replay 提供 resume 和审计边界。渲染、搜索和 Agent 读取 Block，而不直接共享 PTY 缓冲区。
2. **PTY/平台层与领域层隔离。** 当前 `ShellSession`/runner 提供确定性 fake 与受限 real runner；shell integration 通过 OSC 133 解析命令边界，并以保守启发式作为降级。平台层负责登录 shell、PATH 规范化和超时/终止策略，不能绕过安全校验。
3. **LLM 是注入式、BYO-key、mock-first 的外部边界。** `src/llm.rs` 只负责请求/流式响应/解析与错误分类；网络 transport 不进入离线测试。LLM 输出永远是建议，不能直接成为已批准命令。
4. **Agent 执行必须经过显式审批。** Ask 使用 y/e/n，Plan 需要显式 batch gate，Agent shell/edit 操作分别记录审批、执行和结果。`ApprovalLedger` 是不可省略的证据链；拒绝、无效输入、未批准计划均 fail closed。
5. **安全在边界处执行。** 命令拒绝 shell 控制语法；编辑限制在 canonical workspace root、要求唯一替换并先生成 diff；配置 Debug 和证据输出进行 secret redaction。非零退出是确定性故障，不自动重试；API/PTY 瞬态故障才允许有界重试。
6. **发布只交付可验证的本机构建。** `scripts/package-release.sh` 重新构建、生成 target-specific tarball 与 SHA-256，并在全新临时目录执行 `--selftest`。发布不声称跨平台兼容或等价于上游 Warp。

## 后果

- 模块可以用 fake runner 和 fixture 进行确定性测试，不依赖真实终端或模型服务。
- Block JSONL、审批台账和 evidence 文件共同构成可复核记录；任何新增工具都必须接入这三条边界。
- 当前实现明确是 MVP：无 GPU 渲染、云端服务、多平台、多 tab 或隐式自动执行。后续扩展需新增 ADR 或更新本决策。

## 验证依据

- `src/block.rs`, `src/shell.rs`, `src/shell_integration.rs`, `src/persistence.rs`, `src/session.rs`
- `src/llm.rs`, `src/agent.rs`, `src/approval.rs`, `src/security.rs`, `src/fault.rs`
- `docs/release-checklist.md` 与 `evidence/d023-*.txt`
