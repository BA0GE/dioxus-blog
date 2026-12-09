//! 搜索页：按关键词搜索已发布文章。

use dioxus::prelude::*;

use crate::api::{search_articles, suspend_value};
use crate::app::Route;
use crate::pages::listing::{ArticleCard, Pagination};

/// 搜索页。
#[component]
pub fn Search(q: Option<String>, page: Option<u32>) -> Element {
    // 路由参数变化时重挂载（use_server_future 只对信号响应，不会随 props 重新拉取）。
    let key = format!("{q:?}|{page:?}");
    rsx! {
        // 单元素列表包裹：key 变化时重挂载
        // （use_server_future 只对信号响应，且 key 仅在列表 diff 中生效）。
        for _ in 0..1 {
            SearchPage { key: "{key}", q: q.clone(), page }
        }
    }
}

/// 搜索结果主体。
#[component]
fn SearchPage(q: Option<String>, page: Option<u32>) -> Element {
    let query = q.unwrap_or_default();
    let query_for_fetch = query.clone();

    let results = use_server_future(move || search_articles(query_for_fetch.clone(), page))?;
    let page_data = suspend_value(&results)?;

    let trimmed = query.trim().to_string();

    let body: Element = if trimmed.is_empty() {
        rsx! { p { class: "empty-state", "输入关键词搜索文章。" } }
    } else if page_data.items.is_empty() {
        rsx! { p { class: "empty-state", "没有找到与「{trimmed}」相关的文章。" } }
    } else {
        let items = page_data.items.clone();
        let base_route = Route::Search {
            q: Some(trimmed.to_string()),
            page: None,
        };
        rsx! {
            div { class: "article-list",
                for item in items {
                    ArticleCard { item }
                }
            }
            if page_data.total_pages > 1 {
                Pagination {
                    page: page_data.page,
                    total_pages: page_data.total_pages,
                    base_route,
                }
            }
        }
    };

    rsx! {
        section { class: "search-page",
            h1 { class: "listing-heading",
                if trimmed.is_empty() { "搜索" } else { "搜索「{trimmed}」" }
            }
            SearchForm { initial: query }
            if !trimmed.is_empty() {
                p { class: "search-summary",
                    "共 {page_data.total} 条结果"
                }
            }
            {body}
        }
    }
}

/// 搜索表单：提交后导航到搜索路由。
#[component]
fn SearchForm(initial: String) -> Element {
    let navigator = use_navigator();
    let mut keyword = use_signal(move || initial);

    rsx! {
        form { class: "search-form", role: "search",
            onsubmit: move |evt| {
                evt.prevent_default();
                let keyword = keyword();
                let trimmed = keyword.trim().to_string();
                navigator.push(Route::Search {
                    q: if trimmed.is_empty() { None } else { Some(trimmed) },
                    page: None,
                });
            },
            input {
                type: "search",
                name: "q",
                value: keyword,
                oninput: move |evt| keyword.set(evt.value()),
                placeholder: "搜索标题或正文…",
                "aria-label": "搜索关键词",
            }
            button { class: "btn", type: "submit", "搜索" }
        }
    }
}
