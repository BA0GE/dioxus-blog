//! 应用整体布局：页头导航、内容区、页脚。

use dioxus::prelude::*;
use dioxus_logger::tracing;

use crate::api;
use crate::app::Route;
use crate::components::session::{bump_session_version, SESSION_VERSION};
use crate::components::theme::ThemeToggle;
use crate::domain::user::UserDto;

/// 全站布局组件（作为路由 layout 使用）。
#[component]
pub fn AppShell() -> Element {
    let navigator = use_navigator();

    // 错误边界重试键：子树出错后重挂载以重试。
    let mut retry = use_signal(|| 0u32);

    // 当前登录用户：SSR 期间挂起等待；会话版本变化后重新拉取。
    let current_user = use_server_future(move || {
        let _session_version = SESSION_VERSION();
        api::get_current_user()
    })?;

    let logout = move |_| async move {
        if let Err(err) = api::logout_user().await {
            tracing::warn!("logout failed: {err}");
        }
        bump_session_version();
        navigator.push(Route::Home { page: None });
    };

    // None = 加载中；Some(None) = 未登录；Some(Some(dto)) = 已登录。
    let nav_user: Option<Option<UserDto>> = api::suspend_resource(&current_user)?;

    let nav_right: Element = match nav_user {
        None => rsx! {},
        Some(None) => rsx! {
            Link { to: Route::Login {}, class: "nav-link", "登录" }
            Link { to: Route::Register {}, class: "nav-link nav-link-primary", "注册" }
        },
        Some(Some(dto)) => rsx! {
            if dto.role.is_admin() {
                Link { to: Route::AdminDashboard {}, class: "nav-link", "管理后台" }
            }
            Link {
                to: Route::MyArticles { page: None }.href(),
                class: "nav-link",
                "我的文章"
            }
            Link {
                to: Route::Profile { username: dto.username.clone() },
                class: "nav-link",
                "{dto.display_name}"
            }
            button {
                class: "nav-link nav-button",
                onclick: logout,
                "退出"
            }
        },
    };

    rsx! {
        div { id: "app-shell",
            header { id: "site-header",
                nav { class: "header-inner", "aria-label": "主导航",
                    Link { to: Route::Home { page: None }.href(), class: "brand", "Dioxus Blog" }
                    div { class: "header-actions",
                        Link { to: Route::Home { page: None }.href(), class: "nav-link", "首页" }
                        Link { to: Route::Search { q: None, page: None }.href(), class: "nav-link", "搜索" }
                        {nav_right}
                        ThemeToggle {}
                    }
                }
            }
            main { id: "site-main",
                div { class: "container",
                    ErrorBoundary {
                        key: "{retry()}",
                        handle_error: move |_| rsx! {
                            div { class: "error-state", role: "alert",
                                p { "页面加载失败，请重试。" }
                                button {
                                    class: "btn",
                                    onclick: move |_| retry.with_mut(|v| *v += 1),
                                    "重试"
                                }
                            }
                        },
                        Outlet::<Route> {}
                    }
                }
            }
            footer { id: "site-footer",
                div { class: "container",
                    "Powered by Rust + Dioxus"
                    " · "
                    a { href: "/rss.xml", "RSS" }
                }
            }
        }
    }
}
