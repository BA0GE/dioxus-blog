//! 管理后台：文章列表管理。

use dioxus::prelude::*;
use dioxus_logger::tracing;

use crate::api::{admin_delete_article, admin_list_articles, suspend_value};
use crate::app::Route;
use crate::domain::article::{ArticlePageDto, ArticleStatus};

/// 文章管理列表页。
#[component]
pub fn AdminArticles(page: Option<u32>, status: Option<String>) -> Element {
    // 路由参数变化时重挂载（use_server_future 只对信号响应）。
    let key = format!("{page:?}|{status:?}");
    rsx! {
        // 单元素列表包裹：key 变化时重挂载
        // （use_server_future 只对信号响应，且 key 仅在列表 diff 中生效）。
        for _ in 0..1 {
            AdminArticlesPage { key: "{key}", page, status: status.clone() }
        }
    }
}

/// 文章管理列表主体。
#[component]
fn AdminArticlesPage(page: Option<u32>, status: Option<String>) -> Element {
    let mut refresh = use_signal(|| 0u32);
    let mut confirm_delete: Signal<Option<i64>> = use_signal(|| None);

    let status_for_fetch = status.clone();
    let list_resource = use_server_future(move || {
        let _refresh = refresh();
        admin_list_articles(page, status_for_fetch.clone())
    })?;
    let data: ArticlePageDto = suspend_value(&list_resource)?;

    let active_status = status.as_deref().and_then(ArticleStatus::parse);

    let body: Element = if data.items.is_empty() {
        rsx! { p { class: "empty-state", "没有符合条件的文章。" } }
    } else {
        // 预提取 (id, item)，供行内闭包使用。
        let items: Vec<(i64, crate::domain::article::ArticleSummaryDto)> = data
            .items
            .iter()
            .map(|item| (item.id, item.clone()))
            .collect();
        let current_status = status.clone();
        let current_page = page;
        rsx! {
            table { class: "admin-table",
                thead {
                    tr {
                        th { "标题" }
                        th { "状态" }
                        th { "作者" }
                        th { "分类" }
                        th { "更新时间" }
                        th { "操作" }
                    }
                }
                tbody {
                    for (item_id, item) in items {
                        ArticleRow {
                            item,
                            confirming: confirm_delete() == Some(item_id),
                            on_confirm_delete: move |_| async move {
                                match admin_delete_article(item_id).await {
                                    Ok(()) => refresh.with_mut(|v| *v += 1),
                                    Err(err) => tracing::warn!("delete article failed: {err}"),
                                }
                                confirm_delete.set(None);
                            },
                            on_cancel_delete: move |_| confirm_delete.set(None),
                            on_ask_delete: move |_| confirm_delete.set(Some(item_id)),
                        }
                    }
                }
            }
            if data.total_pages > 1 {
                nav { class: "pagination", "aria-label": "分页",
                    if current_page.unwrap_or(1) > 1 {
                        Link {
                            to: Route::AdminArticles {
                                page: Some(current_page.unwrap_or(1) - 1),
                                status: current_status.clone(),
                            },
                            class: "page-link",
                            "上一页"
                        }
                    }
                    span { class: "page-indicator", "{data.page} / {data.total_pages}" }
                    if current_page.unwrap_or(1) < data.total_pages {
                        Link {
                            to: Route::AdminArticles {
                                page: Some(current_page.unwrap_or(1) + 1),
                                status: current_status.clone(),
                            },
                            class: "page-link",
                            "下一页"
                        }
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "admin-articles",
            div { class: "admin-page-header",
                h1 { "文章管理" }
                Link { to: Route::AdminArticleNew {}, class: "btn btn-primary btn-sm", "新建文章" }
            }
            div { class: "filter-bar",
                Link {
                    to: Route::AdminArticles { page: None, status: None }.href(),
                    class: if active_status.is_none() { "filter-chip filter-chip-active" } else { "filter-chip" },
                    "全部"
                }
                Link {
                    to: Route::AdminArticles { page: None, status: Some("published".to_string()) }.href(),
                    class: if active_status == Some(ArticleStatus::Published) { "filter-chip filter-chip-active" } else { "filter-chip" },
                    "已发布"
                }
                Link {
                    to: Route::AdminArticles { page: None, status: Some("draft".to_string()) }.href(),
                    class: if active_status == Some(ArticleStatus::Draft) { "filter-chip filter-chip-active" } else { "filter-chip" },
                    "草稿"
                }
            }
            {body}
        }
    }
}

/// 文章列表行（含删除确认交互）。
#[component]
fn ArticleRow(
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
                Link { to: Route::AdminArticleEdit { id: item.id }, "{item.title}" }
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
            td { "{item.author_name}" }
            td {
                if let Some(category) = &item.category {
                    "{category.name}"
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
