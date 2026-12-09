//! 文章列表共享组件（首页 / 分类页 / 标签页）。

use dioxus::prelude::*;

use crate::api::{get_listing_data, suspend_value};
use crate::app::Route;
use crate::domain::article::{ArticleSummaryDto, ListingDataDto};

/// 文章列表页。
///
/// - `page`：当前页码（来自路由 query）。
/// - `category` / `tag`：过滤条件（slug）。
/// - `heading_slug`：设置后从数据中查找对应名称作为页面标题。
#[component]
pub fn ArticleListing(
    page: Option<u32>,
    category: Option<String>,
    tag: Option<String>,
    heading_slug: Option<String>,
) -> Element {
    let category_for_fetch = category.clone();
    let tag_for_fetch = tag.clone();
    let data_resource = use_server_future(move || {
        get_listing_data(page, category_for_fetch.clone(), tag_for_fetch.clone())
    })?;
    let data: ListingDataDto = suspend_value(&data_resource)?;

    let heading: Option<String> = heading_slug.as_ref().and_then(|slug| {
        data.categories
            .iter()
            .find(|term| term.slug == *slug)
            .or_else(|| data.tags.iter().find(|term| term.slug == *slug))
            .map(|term| term.name.clone())
    });

    let body: Element = if data.articles.items.is_empty() {
        rsx! { p { class: "empty-state", "暂无文章。" } }
    } else {
        let items = data.articles.items.clone();
        // 分页链接基于当前列表路由（首页/分类/标签）。
        let base_route = match (&category, &tag) {
            (Some(slug), _) => Route::Category {
                slug: slug.clone(),
                page: None,
            },
            (None, Some(slug)) => Route::Tag {
                slug: slug.clone(),
                page: None,
            },
            (None, None) => Route::Home { page: None },
        };
        rsx! {
            div { class: "article-list",
                for item in items {
                    ArticleCard { item }
                }
            }
            if data.articles.total_pages > 1 {
                Pagination {
                    page: data.articles.page,
                    total_pages: data.articles.total_pages,
                    base_route,
                }
            }
        }
    };

    let term_nav: Element = rsx! {
        if !data.categories.is_empty() || !data.tags.is_empty() {
            nav { class: "term-nav", "aria-label": "分类与标签",
                if !data.categories.is_empty() {
                    div { class: "term-group",
                        span { class: "term-label", "分类" }
                        for term in data.categories.clone() {
                            Link {
                                to: Route::Category { slug: term.slug.clone(), page: None }.href(),
                                class: "term-chip",
                                "{term.name}"
                            }
                        }
                    }
                }
                if !data.tags.is_empty() {
                    div { class: "term-group",
                        span { class: "term-label", "标签" }
                        for term in data.tags.clone() {
                            Link {
                                to: Route::Tag { slug: term.slug.clone(), page: None }.href(),
                                class: "term-chip",
                                "{term.name}"
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "listing-page",
            if let Some(name) = heading {
                h1 { class: "listing-heading", "{name}" }
            }
            {term_nav}
            {body}
        }
    }
}

/// 文章卡片。
#[component]
pub fn ArticleCard(item: ArticleSummaryDto) -> Element {
    let published = item
        .published_at
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_default();

    rsx! {
        article { class: "article-card",
            if let Some(cover) = &item.cover_path {
                img {
                    class: "article-card-cover",
                    src: "{cover}",
                    alt: "{item.title}",
                    loading: "lazy",
                }
            }
            h2 { class: "article-card-title",
                Link { to: Route::Article { id: item.id }, "{item.title}" }
            }
            if !item.summary.is_empty() {
                p { class: "article-card-summary", "{item.summary}" }
            }
            div { class: "article-card-meta",
                span { class: "article-card-date", "{published}" }
                if let Some(category) = &item.category {
                    Link {
                        to: Route::Category { slug: category.slug.clone(), page: None },
                        class: "term-chip term-chip-sm",
                        "{category.name}"
                    }
                }
                for tag in item.tags.iter() {
                    Link {
                        to: Route::Tag { slug: tag.slug.clone(), page: None },
                        class: "term-chip term-chip-sm",
                        "{tag.name}"
                    }
                }
            }
        }
    }
}

/// 分页控件：基于当前列表路由仅改变页码。
#[component]
pub fn Pagination(page: u32, total_pages: u32, base_route: Route) -> Element {
    let prev_page = page.saturating_sub(1).max(1);
    let next_page = (page + 1).min(total_pages);

    let target = |n: u32| -> Route {
        match &base_route {
            Route::Home { .. } => Route::Home { page: Some(n) },
            Route::Category { slug, .. } => Route::Category {
                slug: slug.clone(),
                page: Some(n),
            },
            Route::Tag { slug, .. } => Route::Tag {
                slug: slug.clone(),
                page: Some(n),
            },
            Route::Search { q, .. } => Route::Search {
                q: q.clone(),
                page: Some(n),
            },
            other => other.clone(),
        }
    };

    rsx! {
        nav { class: "pagination", "aria-label": "分页",
            if page > 1 {
                Link { to: target(prev_page), class: "page-link", "上一页" }
            }
            span { class: "page-indicator", "{page} / {total_pages}" }
            if page < total_pages {
                Link { to: target(next_page), class: "page-link", "下一页" }
            }
        }
    }
}
