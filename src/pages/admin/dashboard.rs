//! 管理仪表盘。
//!
//! P2 阶段为占位页面（含权限检查）；P3 阶段接入文章、评论、用户与分类统计。

use dioxus::prelude::*;

use crate::api::{get_current_user, suspend_resource};
use crate::components::session::SESSION_VERSION;

/// 管理仪表盘。
#[component]
pub fn AdminDashboard() -> Element {
    let guard = use_server_future(move || {
        let _version = SESSION_VERSION();
        get_current_user()
    })?;

    // None = 加载中；Some(None) = 未登录；Some(Some(dto)) = 已登录。
    let state: Option<Option<crate::domain::user::UserDto>> = suspend_resource(&guard)?;

    let body: Element = match state {
        None => rsx! { p { class: "empty-state", "加载中…" } },
        Some(None) => rsx! { p { class: "empty-state", "请先登录。" } },
        Some(Some(dto)) if dto.role.is_admin() => rsx! {
            h1 { "管理后台" }
            p { class: "empty-state",
                "文章、评论、用户与分类管理功能即将在此上线。"
            }
        },
        Some(Some(_)) => rsx! {
            h1 { "管理后台" }
            p { class: "empty-state", "没有权限访问管理后台。" }
        },
    };

    rsx! {
        section { class: "admin-dashboard",
            {body}
        }
    }
}
