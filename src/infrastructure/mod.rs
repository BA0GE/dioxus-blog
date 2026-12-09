//! 基础设施层：数据库、认证、Markdown、文件存储。

#[cfg(not(target_arch = "wasm32"))]
pub mod auth;

#[cfg(not(target_arch = "wasm32"))]
pub mod db;

#[cfg(not(target_arch = "wasm32"))]
pub mod markdown;

#[cfg(not(target_arch = "wasm32"))]
pub mod storage;
