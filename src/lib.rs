//! Dioxus Blog —— 应用库入口。
//!
//! 模块化单体架构：
//! - `app`：应用根组件与路由定义
//! - `components`：可复用 UI 组件
//! - `pages`：页面组件
//! - `domain`：领域模型与业务规则
//! - `application`：应用服务（用例编排）
//! - `infrastructure`：数据库、认证、Markdown、文件存储
//! - `config`：运行配置
//! - `error`：统一错误类型

pub mod api;
pub mod app;
pub mod components;
pub mod config;
pub mod domain;
pub mod error;
pub mod infrastructure;
pub mod pages;

#[cfg(not(target_arch = "wasm32"))]
pub mod application;
