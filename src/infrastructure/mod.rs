//! 基础设施层：数据库、认证、渲染、存储、外部服务。

#[cfg(not(target_arch = "wasm32"))]
pub mod auth;

#[cfg(not(target_arch = "wasm32"))]
pub mod db;

#[cfg(not(target_arch = "wasm32"))]
pub mod mailer;

#[cfg(not(target_arch = "wasm32"))]
pub mod markdown;

#[cfg(not(target_arch = "wasm32"))]
pub mod oauth;

#[cfg(not(target_arch = "wasm32"))]
pub mod storage;
