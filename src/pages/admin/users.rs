//! 管理后台：用户管理。

use dioxus::prelude::*;

use crate::api::{admin_list_users, suspend_value};
use crate::app::Route;
use crate::domain::user::UserAdminPageDto;

/// 用户管理列表页。
#[component]
pub fn AdminUsers(page: Option<u32>) -> Element {
    // 路由参数变化时重挂载（use_server_future 只对信号响应）。
    let key = format!("{page:?}");
    rsx! {
        // 单元素列表包裹：key 变化时重挂载
        // （use_server_future 只对信号响应，且 key 仅在列表 diff 中生效）。
        for _ in 0..1 {
            AdminUsersPage { key: "{key}", page }
        }
    }
}

/// 用户管理列表主体。
#[component]
fn AdminUsersPage(page: Option<u32>) -> Element {
    let list_resource = use_server_future(move || admin_list_users(page))?;
    let data: UserAdminPageDto = suspend_value(&list_resource)?;

    let body: Element = if data.items.is_empty() {
        rsx! { p { class: "empty-state", "还没有用户。" } }
    } else {
        let current_page = page;
        rsx! {
            table { class: "admin-table",
                thead {
                    tr {
                        th { "用户" }
                        th { "邮箱" }
                        th { "角色" }
                        th { "注册时间" }
                    }
                }
                tbody {
                    for user in data.items.iter() {
                        tr {
                            td {
                                Link {
                                    to: Route::Profile { username: user.username.clone() },
                                    "{user.display_name}"
                                }
                                " "
                                span { class: "form-hint", "@{user.username}" }
                            }
                            td { "{user.email}" }
                            td {
                                if user.role.is_admin() {
                                    span { class: "badge badge-published", "管理员" }
                                } else {
                                    span { class: "badge badge-draft", "用户" }
                                }
                            }
                            td {
                                "{user.created_at.format(\"%Y-%m-%d\")}"
                            }
                        }
                    }
                }
            }
            if data.total_pages > 1 {
                nav { class: "pagination", "aria-label": "分页",
                    if current_page.unwrap_or(1) > 1 {
                        Link {
                            to: Route::AdminUsers { page: Some(current_page.unwrap_or(1) - 1) },
                            class: "page-link",
                            "上一页"
                        }
                    }
                    span { class: "page-indicator", "{data.page} / {data.total_pages}" }
                    if current_page.unwrap_or(1) < data.total_pages {
                        Link {
                            to: Route::AdminUsers { page: Some(current_page.unwrap_or(1) + 1) },
                            class: "page-link",
                            "下一页"
                        }
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "admin-users",
            div { class: "admin-page-header",
                h1 { "用户管理" }
                span { class: "form-hint", "共 {data.total} 位用户" }
            }
            {body}
        }
    }
}
