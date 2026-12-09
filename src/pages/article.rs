//! 文章详情页。

use dioxus::prelude::*;

use crate::api::{
    add_comment, delete_comment, friendly_message, get_article_detail, get_comments,
    get_current_user, suspend_resource, suspend_value, toggle_like,
};
use crate::app::Route;
use crate::components::session::SESSION_VERSION;
use crate::domain::article::ArticleDetailDto;
use crate::domain::comment::CommentDto;
use crate::domain::user::UserDto;

/// 文章详情页。
#[component]
pub fn Article(id: i64) -> Element {
    // 路由参数变化时重挂载（use_server_future 只对信号响应）。
    let key = format!("{id}");
    rsx! {
        // 单元素列表包裹：key 变化时重挂载
        // （use_server_future 只对信号响应，且 key 仅在列表 diff 中生效）。
        for _ in 0..1 {
            ArticlePage { key: "{key}", id }
        }
    }
}

/// 文章详情主体。
#[component]
fn ArticlePage(id: i64) -> Element {
    let detail_resource = use_server_future(move || get_article_detail(id))?;
    let detail: Option<Option<ArticleDetailDto>> = suspend_resource(&detail_resource)?;

    let body: Element = match detail {
        None => rsx! { p { class: "empty-state", "加载中…" } },
        Some(None) => rsx! {
            div {
                p { class: "empty-state", "文章不存在或尚未发布。" }
                Link { to: Route::Home { page: None }.href(), "返回首页" }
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
    let views = article.view_count;

    // 目录：渲染后 HTML 中带 id 的标题（≥2 个时显示）。
    let headings = crate::domain::article::extract_headings(&article.content_html);
    let toc: Element = if headings.len() >= 2 {
        let items = headings.clone();
        rsx! {
            nav { class: "article-toc", "aria-label": "文章目录",
                strong { "目录" }
                for heading in items {
                    a {
                        href: "#{heading.id}",
                        class: "toc-level-{heading.level}",
                        "{heading.text}"
                    }
                }
            }
        }
    } else {
        rsx! {}
    };

    rsx! {
        document::Meta { name: "description", content: article.summary.clone() }
        document::Meta { property: "og:title", content: article.title.clone() }
        document::Meta { property: "og:description", content: article.summary.clone() }
        document::Meta { property: "og:type", content: "article" }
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
                    span { class: "article-views", "{views} 次阅读" }
                }
                div { class: "article-terms",
                    if let Some(category) = &article.category {
                        Link {
                            to: Route::Category { slug: category.slug.clone(), page: None }.href(),
                            class: "term-chip",
                            "{category.name}"
                        }
                    }
                    for tag in article.tags.iter() {
                        Link {
                            to: Route::Tag { slug: tag.slug.clone(), page: None }.href(),
                            class: "term-chip",
                            "{tag.name}"
                        }
                    }
                }
            }
            if let Some(cover) = &article.cover_path {
                img { class: "article-cover", src: "{cover}", alt: "{article.title}" }
            }
            {toc}
            div {
                class: "article-content",
                dangerous_inner_html: article.content_html,
            }
            LikeBar {
                article_id: article.id,
                initial_liked: article.liked_by_me,
                initial_count: article.like_count,
            }
            CommentsSection {
                article_id: article.id,
                initial_count: article.comment_count,
            }
        }
    }
}

/// 点赞栏。
#[component]
fn LikeBar(article_id: i64, initial_liked: bool, initial_count: i64) -> Element {
    let mut liked = use_signal(move || initial_liked);
    let mut count = use_signal(move || initial_count);
    let mut busy = use_signal(|| false);
    let mut hint: Signal<Option<String>> = use_signal(|| None);

    rsx! {
        div { class: "like-bar",
            button {
                class: if liked() { "btn-like liked" } else { "btn-like" },
                r#type: "button",
                disabled: busy,
                "aria-pressed": liked(),
                onclick: move |_| async move {
                    busy.set(true);
                    hint.set(None);
                    match toggle_like(article_id).await {
                        Ok(state) => {
                            liked.set(state.liked);
                            count.set(state.count);
                        }
                        Err(err) => hint.set(Some(friendly_message(&err))),
                    }
                    busy.set(false);
                },
                if liked() { "★" } else { "☆" }
                " 点赞"
            }
            span { class: "like-count", "{count()}" }
            if let Some(message) = hint() {
                span { class: "form-hint", "{message}" }
            }
        }
    }
}

/// 评论区：列表 + 发表表单 + 删除。
#[component]
fn CommentsSection(article_id: i64, initial_count: i64) -> Element {
    // 评论列表版本：新增/删除后自增触发重新拉取。
    let mut version = use_signal(|| 0u32);

    let comments_resource = use_server_future(move || {
        let _version = version();
        get_comments(article_id)
    })?;
    let comments: Vec<CommentDto> = suspend_value(&comments_resource)?;

    // 当前访问者（决定是否显示表单）。
    let viewer_resource = use_server_future(move || {
        let _session_version = SESSION_VERSION();
        get_current_user()
    })?;
    let viewer: Option<Option<UserDto>> = suspend_resource(&viewer_resource)?;

    let count = comments.len();
    let _ = initial_count;

    let form: Element = match viewer {
        Some(Some(_)) => rsx! { CommentForm { article_id, on_added: move || version += 1 } },
        Some(None) => rsx! {
            p { class: "form-hint",
                "登录后可发表评论。"
                " "
                Link { to: Route::Login {}, "去登录" }
            }
        },
        None => rsx! {},
    };

    let list: Element = if comments.is_empty() {
        rsx! { p { class: "empty-state", "暂无评论。" } }
    } else {
        let items = comments.clone();
        rsx! {
            ol { class: "comment-list",
                for item in items {
                    CommentItem {
                        comment: item,
                        on_deleted: move || version += 1,
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "comments-section", id: "comments",
            h2 { "评论（{count}）" }
            {list}
            {form}
        }
    }
}

/// 单条评论。
#[component]
fn CommentItem(comment: CommentDto, on_deleted: Callback) -> Element {
    let date = comment.created_at.format("%Y-%m-%d %H:%M").to_string();
    let mut busy = use_signal(|| false);

    rsx! {
        li { class: "comment-item",
            div { class: "comment-meta",
                Link {
                    to: Route::Profile { username: comment.author_username.clone() },
                    class: "comment-author",
                    "{comment.author_name}"
                }
                span { class: "comment-date", "{date}" }
                if comment.can_delete {
                    button {
                        class: "comment-delete",
                        r#type: "button",
                        disabled: busy,
                        onclick: move |_| async move {
                            busy.set(true);
                            let _ = delete_comment(comment.id).await;
                            on_deleted.call(());
                            busy.set(false);
                        },
                        "删除"
                    }
                }
            }
            p { class: "comment-content", "{comment.content}" }
        }
    }
}

/// 发表评论表单。
#[component]
fn CommentForm(article_id: i64, on_added: Callback) -> Element {
    let mut content = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);

    let status_block: Element = match error() {
        Some(message) => rsx! { p { class: "form-error", role: "alert", "{message}" } },
        None => rsx! {},
    };

    rsx! {
        form { class: "comment-form",
            onsubmit: move |evt| {
                evt.prevent_default();
                let value = content();
                let on_added = on_added;
                async move {
                    busy.set(true);
                    error.set(None);
                    match add_comment(article_id, value).await {
                        Ok(_) => {
                            content.set(String::new());
                            on_added.call(());
                        }
                        Err(err) => error.set(Some(friendly_message(&err))),
                    }
                    busy.set(false);
                }
            },
            {status_block}
            label { for: "comment-input", "发表评论" }
            textarea {
                id: "comment-input",
                value: content,
                oninput: move |evt| content.set(evt.value()),
                rows: 3,
                maxlength: 1000,
                required: true,
                placeholder: "友善评论…"
            }
            button { class: "btn btn-primary", type: "submit", disabled: busy,
                if busy() { "发送中…" } else { "发表评论" }
            }
        }
    }
}
