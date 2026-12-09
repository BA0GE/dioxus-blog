//! 管理后台：评论管理。

use dioxus::prelude::*;
use dioxus_logger::tracing;

use crate::api::{admin_list_comments, delete_comment, suspend_value};
use crate::app::Route;
use crate::domain::comment::{AdminCommentDto, CommentAdminPageDto};

/// 评论管理列表页。
#[component]
pub fn AdminComments(page: Option<u32>) -> Element {
    // 路由参数变化时重挂载（use_server_future 只对信号响应）。
    let key = format!("{page:?}");
    rsx! {
        // 单元素列表包裹：key 变化时重挂载
        // （use_server_future 只对信号响应，且 key 仅在列表 diff 中生效）。
        for _ in 0..1 {
            AdminCommentsPage { key: "{key}", page }
        }
    }
}

/// 评论管理列表主体。
#[component]
fn AdminCommentsPage(page: Option<u32>) -> Element {
    let mut refresh = use_signal(|| 0u32);
    let mut confirm_delete: Signal<Option<i64>> = use_signal(|| None);

    let list_resource = use_server_future(move || {
        let _refresh = refresh();
        admin_list_comments(page)
    })?;
    let data: CommentAdminPageDto = suspend_value(&list_resource)?;

    let body: Element = if data.items.is_empty() {
        rsx! { p { class: "empty-state", "还没有评论。" } }
    } else {
        // 预提取 (id, item)，供行内闭包使用。
        let items: Vec<(i64, AdminCommentDto)> = data
            .items
            .iter()
            .map(|item| (item.id, item.clone()))
            .collect();
        let current_page = page;
        rsx! {
            table { class: "admin-table",
                thead {
                    tr {
                        th { "文章" }
                        th { "作者" }
                        th { "内容" }
                        th { "时间" }
                        th { "操作" }
                    }
                }
                tbody {
                    for (comment_id, item) in items {
                        CommentRow {
                            item,
                            confirming: confirm_delete() == Some(comment_id),
                            on_confirm_delete: move |_| async move {
                                match delete_comment(comment_id).await {
                                    Ok(()) => refresh.with_mut(|v| *v += 1),
                                    Err(err) => tracing::warn!("delete comment failed: {err}"),
                                }
                                confirm_delete.set(None);
                            },
                            on_cancel_delete: move |_| confirm_delete.set(None),
                            on_ask_delete: move |_| confirm_delete.set(Some(comment_id)),
                        }
                    }
                }
            }
            if data.total_pages > 1 {
                nav { class: "pagination", "aria-label": "分页",
                    if current_page.unwrap_or(1) > 1 {
                        Link {
                            to: Route::AdminComments { page: Some(current_page.unwrap_or(1) - 1) },
                            class: "page-link",
                            "上一页"
                        }
                    }
                    span { class: "page-indicator", "{data.page} / {data.total_pages}" }
                    if current_page.unwrap_or(1) < data.total_pages {
                        Link {
                            to: Route::AdminComments { page: Some(current_page.unwrap_or(1) + 1) },
                            class: "page-link",
                            "下一页"
                        }
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "admin-comments",
            div { class: "admin-page-header",
                h1 { "评论管理" }
                span { class: "form-hint", "共 {data.total} 条评论" }
            }
            {body}
        }
    }
}

/// 评论列表行（含删除确认交互）。
#[component]
fn CommentRow(
    item: AdminCommentDto,
    confirming: bool,
    on_confirm_delete: EventHandler<MouseEvent>,
    on_cancel_delete: EventHandler<MouseEvent>,
    on_ask_delete: EventHandler<MouseEvent>,
) -> Element {
    let created = item.created_at.format("%Y-%m-%d %H:%M").to_string();
    let content = if item.content.chars().count() > 80 {
        let truncated: String = item.content.chars().take(80).collect();
        format!("{truncated}…")
    } else {
        item.content.clone()
    };

    rsx! {
        tr {
            td {
                Link { to: Route::Article { id: item.article_id }, "{item.article_title}" }
            }
            td {
                Link {
                    to: Route::Profile { username: item.author_username.clone() },
                    "{item.author_name}"
                }
            }
            td { class: "comment-cell", "{content}" }
            td { "{created}" }
            td { class: "row-actions",
                if confirming {
                    button { class: "btn btn-sm btn-danger", onclick: on_confirm_delete, "确认删除" }
                    button { class: "btn btn-sm", onclick: on_cancel_delete, "取消" }
                } else {
                    button { class: "btn btn-sm btn-danger", onclick: on_ask_delete, "删除" }
                }
            }
        }
    }
}
