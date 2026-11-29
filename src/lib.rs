//! termblock 库根(Day 1 骨架)。
//!
//! 对标 warpdotdev/warp 的 Block 终端范式(研究 pin v0.2026.06.03,AGPL-3.0),
//! 独立净室实现:只学习行为与接口,不复制上游代码。
//! 后续模块按路线图生长:pty(D2)、shell integration(D4)、persistence(D5)、ai(D9)。

pub mod agent;
pub mod approval;
pub mod block;
pub mod cli;
pub mod config;
pub mod edit;
pub mod fault;
pub mod llm;
pub mod persistence;
pub mod platform;
pub mod render;
pub mod search;
pub mod security;
pub mod session;
pub mod shell;
pub mod shell_integration;
