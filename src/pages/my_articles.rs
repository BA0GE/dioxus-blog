//! 个人投稿：我的文章列表。

use dioxus::prelude::*;
use dioxus_logger::tracing;

use crate::api::{my_articles, my_delete_article, suspend_value};
use crate::app::Route;
use crate::domain::article::ArticlePageDto;

/// 我的文章列表页（所有登录用户）。
#[component]
pub fn MyArticles(page: Option<u32>) -> Element {
    let mut refresh = use_signal(|| 0u32);
    let mut confirm_delete: Signal<Option<i64>> = use_signal(|| None);

    let list_resource = use_server_future(move || {
        let _refresh = refresh();
        my_articles(page)
    })?;
    let data: ArticlePageDto = suspend_value(&list_resource)?;

    let body: Element = if data.items.is_empty() {
        rsx! {
            p { class: "empty-state", "还没有文章。" }
            " "
            Link { to: Route::MyArticleNew {}, class: "btn btn-primary", "写第一篇文章" }
        }
    } else {
        let items: Vec<(i64, crate::domain::article::ArticleSummaryDto)> = data
            .items
            .iter()
            .map(|item| (item.id, item.clone()))
            .collect();
        let current_page = page;
        rsx! {
            table { class: "admin-table",
                thead {
                    tr {
                        th { "标题" }
                        th { "状态" }
                        th { "更新时间" }
                        th { "操作" }
                    }
                }
                tbody {
                    for (article_id, item) in items {
                        MyArticleRow {
                            item,
                            confirming: confirm_delete() == Some(article_id),
                            on_confirm_delete: move |_| async move {
                                match my_delete_article(article_id).await {
                                    Ok(()) => refresh.with_mut(|v| *v += 1),
                                    Err(err) => tracing::warn!("delete my article failed: {err}"),
                                }
                                confirm_delete.set(None);
                            },
                            on_cancel_delete: move |_| confirm_delete.set(None),
                            on_ask_delete: move |_| confirm_delete.set(Some(article_id)),
                        }
                    }
                }
            }
            if data.total_pages > 1 {
                nav { class: "pagination", "aria-label": "分页",
                    if current_page.unwrap_or(1) > 1 {
                        Link {
                            to: Route::MyArticles { page: Some(current_page.unwrap_or(1) - 1) },
                            class: "page-link",
                            "上一页"
                        }
                    }
                    span { class: "page-indicator", "{data.page} / {data.total_pages}" }
                    if current_page.unwrap_or(1) < data.total_pages {
                        Link {
                            to: Route::MyArticles { page: Some(current_page.unwrap_or(1) + 1) },
                            class: "page-link",
                            "下一页"
                        }
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "my-articles",
            div { class: "admin-page-header",
                h1 { "我的文章" }
                Link { to: Route::MyArticleNew {}, class: "btn btn-primary btn-sm", "新建文章" }
            }
            {body}
        }
    }
}

/// 我的文章行（含删除确认）。
#[component]
fn MyArticleRow(
    item: crate::domain::article::ArticleSummaryDto,
    confirming: bool,
    on_confirm_delete: EventHandler<MouseEvent>,
    on_cancel_delete: EventHandler<MouseEvent>,
    on_ask_delete: EventHandler<MouseEvent>,
) -> Element {
    let updated = item.updated_at.format("%Y-%m-%d %H:%M").to_string();

    rsx! {
        tr {
            td {
                Link { to: Route::MyArticleEdit { id: item.id }, "{item.title}" }
            }
            td {
                if item.scheduled {
                    span { class: "badge badge-scheduled", "定时" }
                } else if item.status.is_published() {
                    span { class: "badge badge-published", "已发布" }
                } else {
                    span { class: "badge badge-draft", "草稿" }
                }
            }
            td { "{updated}" }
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
