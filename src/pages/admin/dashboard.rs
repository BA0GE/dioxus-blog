//! 管理仪表盘：统计概览与快捷入口。

use dioxus::prelude::*;

use crate::api::{admin_stats, get_current_user, suspend_resource, suspend_value};
use crate::app::Route;
use crate::components::session::SESSION_VERSION;
use crate::domain::article::AdminStatsDto;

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
        Some(Some(dto)) if dto.role.is_admin() => rsx! { StatsPanel {} },
        Some(Some(_)) => rsx! { p { class: "empty-state", "没有权限访问管理后台。" } },
    };

    rsx! {
        section { class: "admin-dashboard",
            h1 { "仪表盘" }
            {body}
        }
    }
}

/// 统计面板（仅管理员挂载）。
#[component]
fn StatsPanel() -> Element {
    let stats_resource = use_server_future(admin_stats)?;
    let stats: AdminStatsDto = suspend_value(&stats_resource)?;

    rsx! {
        div { class: "stats-grid",
            div { class: "stat-card",
                span { class: "stat-value", "{stats.articles_total}" }
                span { class: "stat-label", "文章总数" }
            }
            div { class: "stat-card",
                span { class: "stat-value", "{stats.articles_published}" }
                span { class: "stat-label", "已发布" }
            }
            div { class: "stat-card",
                span { class: "stat-value", "{stats.categories}" }
                span { class: "stat-label", "分类" }
            }
            div { class: "stat-card",
                span { class: "stat-value", "{stats.tags}" }
                span { class: "stat-label", "标签" }
            }
            div { class: "stat-card",
                span { class: "stat-value", "{stats.users}" }
                span { class: "stat-label", "用户" }
            }
            div { class: "stat-card",
                span { class: "stat-value", "{stats.comments}" }
                span { class: "stat-label", "评论" }
            }
            div { class: "stat-card",
                span { class: "stat-value", "{stats.likes}" }
                span { class: "stat-label", "点赞" }
            }
            div { class: "stat-card",
                span { class: "stat-value", "{stats.views_total}" }
                span { class: "stat-label", "总阅读量" }
            }
        }
        nav { class: "quick-links", "aria-label": "快捷操作",
            Link { to: Route::AdminArticleNew {}, class: "btn btn-primary", "新建文章" }
            Link { to: Route::AdminArticles { page: None, status: None }.href(), class: "btn", "文章管理" }
            Link { to: Route::AdminCategories {}, class: "btn", "分类管理" }
            Link { to: Route::AdminTags {}, class: "btn", "标签管理" }
            Link { to: Route::AdminImport {}, class: "btn", "Markdown 导入" }
        }
    }
}
