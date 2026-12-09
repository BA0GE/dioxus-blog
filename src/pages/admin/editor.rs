//! 管理后台：文章编辑器（新建 / 编辑）。

use dioxus::prelude::*;
use dioxus_logger::tracing;

use crate::api::{
    admin_save_article, admin_upload_image, editor_data, friendly_message, my_save_article,
    render_preview, suspend_value,
};
use crate::app::Route;
use crate::domain::article::{ArticleEditDto, EditorDataDto, SaveArticleForm};
use crate::domain::taxonomy::TermDto;

/// 新建文章页（管理后台）。
#[component]
pub fn AdminArticleNew() -> Element {
    rsx! { EditorFormShell { article_id: None, mine: false } }
}

/// 编辑文章页（管理后台）。
#[component]
pub fn AdminArticleEdit(id: i64) -> Element {
    rsx! { EditorFormShell { article_id: Some(id), mine: false } }
}

/// 新建文章页（个人投稿）。
#[component]
pub fn MyArticleNew() -> Element {
    rsx! { EditorFormShell { article_id: None, mine: true } }
}

/// 编辑文章页（个人投稿）。
#[component]
pub fn MyArticleEdit(id: i64) -> Element {
    rsx! { EditorFormShell { article_id: Some(id), mine: true } }
}

/// 外层：拉取编辑器数据并挂起；内层：表单（数据就绪后初始化）。
///
/// `mine` = true 时为用户投稿入口（个人文章），false 为管理后台入口。
#[component]
pub fn EditorFormShell(article_id: Option<i64>, mine: bool) -> Element {
    let data_resource = use_server_future(move || editor_data(article_id, mine))?;
    let data: EditorDataDto = suspend_value(&data_resource)?;

    if let Some(article) = &data.article {
        if article.id.is_none() {
            // 理论上不会发生：get_for_edit 返回的文章总是带 id。
            tracing::warn!("editor article without id");
        }
    }

    rsx! { EditorForm { data, mine } }
}

/// 文章编辑表单。
#[component]
fn EditorForm(data: EditorDataDto, mine: bool) -> Element {
    let navigator = use_navigator();

    let article: Option<ArticleEditDto> = data.article;
    let categories: Vec<TermDto> = data.categories;

    // 先提取初始值，避免每个信号闭包各自捕获 article。
    let initial_title = article
        .as_ref()
        .map(|a| a.title.clone())
        .unwrap_or_default();
    let initial_summary = article
        .as_ref()
        .map(|a| a.summary.clone())
        .unwrap_or_default();
    let initial_content = article
        .as_ref()
        .map(|a| a.content_md.clone())
        .unwrap_or_default();
    let initial_category = article
        .as_ref()
        .and_then(|a| a.category_id)
        .map(|id| id.to_string())
        .unwrap_or_default();
    let initial_tags = article
        .as_ref()
        .map(|a| a.tag_names.join(", "))
        .unwrap_or_default();
    let initial_cover = article
        .as_ref()
        .and_then(|a| a.cover_path.clone())
        .unwrap_or_default();
    // datetime-local 的值格式（UTC 展示）。
    let initial_publish = article
        .as_ref()
        .and_then(|a| {
            a.status.is_published().then(|| {
                a.published_at
                    .map(|at| at.format("%Y-%m-%dT%H:%M").to_string())
            })
        })
        .flatten()
        .unwrap_or_default();
    let is_edit = article.is_some();
    let article_id = article.as_ref().and_then(|a| a.id);
    let was_published = article
        .as_ref()
        .map(|a| a.status.is_published())
        .unwrap_or(false);

    let mut title = use_signal(move || initial_title);
    let mut summary = use_signal(move || initial_summary);
    let mut content_md = use_signal(move || initial_content);
    let mut category_value = use_signal(move || initial_category);
    let mut tag_names = use_signal(move || initial_tags);
    let mut cover_value = use_signal(move || initial_cover);
    let mut publish_at = use_signal(move || initial_publish);
    let mut publish = use_signal(move || was_published);
    let mut busy = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut preview_html: Signal<Option<String>> = use_signal(|| None);
    let mut show_preview = use_signal(|| false);

    let status_block: Element = match error() {
        Some(message) => rsx! { p { class: "form-error", role: "alert", "{message}" } },
        None => rsx! {},
    };

    let preview_block: Element = match (show_preview(), preview_html()) {
        (true, Some(html)) => rsx! {
            div { class: "editor-preview",
                h2 { "预览" }
                div { class: "article-content", dangerous_inner_html: html }
            }
        },
        _ => rsx! {},
    };

    rsx! {
        section { class: "admin-editor",
            h1 { if is_edit { "编辑文章" } else { "新建文章" } }
            {status_block}
            form {
                onsubmit: move |evt| {
                    evt.prevent_default();
                    let title = title();
                    let summary = summary();
                    let content_md = content_md();
                    let category_value = category_value();
                    let tag_names = tag_names();
                    let cover_value = cover_value();
                    let publish_at = publish_at();
                    let publish = publish();
                    let mine = mine;
                    let navigator = navigator;
                    async move {
                        busy.set(true);
                        error.set(None);
                        let category_id = category_value.parse::<i64>().ok();
                        let tags: Vec<String> = tag_names
                            .split([',', '，'])
                            .map(str::trim)
                            .filter(|t| !t.is_empty())
                            .map(str::to_string)
                            .collect();
                        let cover_path = if cover_value.is_empty() {
                            None
                        } else {
                            Some(cover_value)
                        };
                        let form = SaveArticleForm {
                            id: article_id,
                            title,
                            summary,
                            content_md,
                            cover_path,
                            category_id,
                            tag_names: tags,
                            published: publish,
                            publish_at: if publish_at.is_empty() {
                                None
                            } else {
                                Some(publish_at)
                            },
                        };
                        let saved = if mine {
                            my_save_article(form).await
                        } else {
                            admin_save_article(form).await
                        };
                        match saved {
                            Ok(_) => {
                                if mine {
                                    navigator.push(Route::MyArticles { page: None });
                                } else {
                                    navigator.push(Route::AdminArticles {
                                        page: None,
                                        status: None,
                                    });
                                }
                            }
                            Err(err) => error.set(Some(friendly_message(&err))),
                        }
                        busy.set(false);
                    }
                },
                div { class: "form-field",
                    label { for: "editor-title", "标题" }
                    input {
                        id: "editor-title",
                        value: title,
                        oninput: move |evt| title.set(evt.value()),
                        maxlength: 100,
                        required: true,
                    }
                }
                div { class: "form-field",
                    label { for: "editor-summary", "摘要" }
                    textarea {
                        id: "editor-summary",
                        value: summary,
                        oninput: move |evt| summary.set(evt.value()),
                        rows: 2,
                        maxlength: 200,
                        placeholder: "留空时自动从正文派生"
                    }
                }
                div { class: "editor-meta-row",
                    div { class: "form-field",
                        label { for: "editor-category", "分类" }
                        select {
                            id: "editor-category",
                            value: category_value,
                            onchange: move |evt| category_value.set(evt.value()),
                            option {
                                value: "",
                                selected: category_value().is_empty(),
                                "未分类"
                            }
                            for category in categories.iter() {
                                option {
                                    value: "{category.id}",
                                    selected: category_value() == category.id.to_string(),
                                    "{category.name}"
                                }
                            }
                        }
                    }
                    div { class: "form-field",
                        label { for: "editor-tags", "标签" }
                        input {
                            id: "editor-tags",
                            value: tag_names,
                            oninput: move |evt| tag_names.set(evt.value()),
                            placeholder: "多个标签用逗号分隔"
                        }
                        span { class: "form-hint", "不存在的标签会自动创建" }
                    }
                }
                div { class: "form-field",
                    label { for: "editor-cover", "封面图片" }
                    input {
                        id: "editor-cover",
                        name: "cover",
                        r#type: "file",
                        accept: "image/png,image/jpeg,image/gif,image/webp,image/avif",
                        onchange: move |evt| {
                            async move {
                                let file = match evt.data().get_first("cover") {
                                    Some(FormValue::File(Some(file))) => file,
                                    _ => {
                                        cover_value.set(String::new());
                                        return;
                                    }
                                };
                                let name = file.name();
                                match file.read_bytes().await {
                                    Ok(bytes) => {
                                        match admin_upload_image(name, bytes.to_vec()).await {
                                            Ok(url) => cover_value.set(url),
                                            Err(err) => {
                                                error.set(Some(friendly_message(&err)));
                                            }
                                        }
                                    }
                                    Err(_) => error.set(Some("图片读取失败".to_string())),
                                }
                            }
                        },
                    }
                    span { class: "form-hint", "支持 png / jpg / gif / webp / avif，最大 2 MB" }
                    if !cover_value().is_empty() {
                        div { class: "cover-preview",
                            img { src: "{cover_value()}", alt: "封面预览" }
                            button {
                                class: "btn btn-sm",
                                r#type: "button",
                                onclick: move |_| cover_value.set(String::new()),
                                "移除封面"
                            }
                        }
                    }
                }
                div { class: "form-field",
                    label { for: "editor-publish-at", "发布 / 定时时间" }
                    input {
                        id: "editor-publish-at",
                        r#type: "datetime-local",
                        value: publish_at,
                        oninput: move |evt| publish_at.set(evt.value()),
                    }
                    span { class: "form-hint",
                        "留空 = 立即发布；未来时间 = 定时发布（到点自动公开）"
                    }
                }
                div { class: "form-field",
                    label { for: "editor-content", "正文（Markdown）" }
                    textarea {
                        id: "editor-content",
                        value: content_md,
                        oninput: move |evt| content_md.set(evt.value()),
                        rows: 18,
                        required: true,
                        class: "editor-textarea",
                    }
                }
                div { class: "editor-actions",
                    button {
                        class: "btn",
                        r#type: "button",
                        onclick: {
                            move |_| async move {
                                match render_preview(content_md()).await {
                                    Ok(html) => {
                                        preview_html.set(Some(html));
                                        show_preview.set(true);
                                    }
                                    Err(err) => error.set(Some(friendly_message(&err))),
                                }
                            }
                        },
                        "预览"
                    }
                    button {
                        class: "btn",
                        r#type: "button",
                        onclick: move |_| show_preview.set(false),
                        "隐藏预览"
                    }
                    button { class: "btn", type: "submit", disabled: busy,
                        onclick: move |_| publish.set(false),
                        "保存草稿"
                    }
                    button { class: "btn btn-primary", type: "submit", disabled: busy,
                        onclick: move |_| publish.set(true),
                        if busy() { "保存中…" } else if is_edit && was_published { "保存并发布" } else { "发布" }
                    }
                }
            }
            {preview_block}
        }
    }
}
