//! 文章详情页。

use dioxus::prelude::*;

use crate::api::{get_article_detail, suspend_resource};
use crate::app::Route;
use crate::domain::article::ArticleDetailDto;

/// 文章详情页。
#[component]
pub fn Article(id: i64) -> Element {
    let detail_resource = use_server_future(move || get_article_detail(id))?;
    let detail: Option<Option<ArticleDetailDto>> = suspend_resource(&detail_resource)?;

    let body: Element = match detail {
        None => rsx! { p { class: "empty-state", "加载中…" } },
        Some(None) => rsx! {
            div {
                p { class: "empty-state", "文章不存在或尚未发布。" }
                Link { to: Route::Home { page: None }, "返回首页" }
            }
        },
        Some(Some(article)) => rsx! { ArticleView { article } },
    };

    rsx! {
        section { class: "article-page",
            {body}
        }
    }
}

/// 文章主体。
#[component]
fn ArticleView(article: ArticleDetailDto) -> Element {
    let published = article
        .published_at
        .map(|date| date.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default();

    rsx! {
        article { class: "article-detail",
            header { class: "article-header",
                h1 { "{article.title}" }
                div { class: "article-meta",
                    Link {
                        to: Route::Profile { username: article.author_username.clone() },
                        class: "article-author",
                        "{article.author_name}"
                    }
                    if !published.is_empty() {
                        span { class: "article-date", "发布于 {published}" }
                    }
                }
                div { class: "article-terms",
                    if let Some(category) = &article.category {
                        Link {
                            to: Route::Category { slug: category.slug.clone(), page: None },
                            class: "term-chip",
                            "{category.name}"
                        }
                    }
                    for tag in article.tags.iter() {
                        Link {
                            to: Route::Tag { slug: tag.slug.clone(), page: None },
                            class: "term-chip",
                            "{tag.name}"
                        }
                    }
                }
            }
            if let Some(cover) = &article.cover_path {
                img { class: "article-cover", src: "{cover}", alt: "{article.title}" }
            }
            div {
                class: "article-content",
                dangerous_inner_html: article.content_html,
            }
            section { class: "article-comments", id: "comments",
                p { class: "empty-state", "评论区即将上线。" }
            }
        }
    }
}
