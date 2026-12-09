//! 管理后台：Markdown 文件导入。

use dioxus::prelude::*;

use crate::api::{admin_import_markdown, friendly_message};
use crate::app::Route;
use crate::domain::article::ImportResultDto;

/// 导入页：选择 .md 文件（可多选），导入为草稿文章。
#[component]
pub fn AdminImport() -> Element {
    let mut busy = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut results: Signal<Vec<ImportResultDto>> = use_signal(Vec::new);
    let mut failed: Signal<Vec<String>> = use_signal(Vec::new);

    let status_block: Element = match error() {
        Some(message) => rsx! { p { class: "form-error", role: "alert", "{message}" } },
        None => rsx! {},
    };

    let results_block: Element = if results().is_empty() && failed().is_empty() {
        rsx! {}
    } else {
        let ok_items = results().clone();
        let fail_items = failed().clone();
        rsx! {
            div { class: "import-results",
                if !ok_items.is_empty() {
                    ul { class: "import-ok-list",
                        for item in ok_items {
                            li {
                                Link {
                                    to: Route::AdminArticleEdit { id: item.article_id },
                                    "{item.title}"
                                }
                                span { class: "form-hint",
                                    if let Some(category) = &item.category {
                                        " 分类：{category}"
                                    }
                                    " 标签：{item.tag_count} 个"
                                }
                            }
                        }
                    }
                }
                if !fail_items.is_empty() {
                    ul { class: "import-fail-list",
                        for name in fail_items {
                            li { "{name}" }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "admin-import",
            h1 { "Markdown 导入" }
            p { class: "form-hint",
                "选择带或不带 YAML Front Matter 的 .md 文件；导入结果为草稿，可在文章管理中编辑发布。"
                " Front Matter 支持 title / summary / tags / category 字段。"
            }
            {status_block}
            form {
                onsubmit: move |evt| {
                    evt.prevent_default();
                    let files = evt
                        .data()
                        .get("files")
                        .into_iter()
                        .filter_map(|value| match value {
                            FormValue::File(file) => file,
                            FormValue::Text(_) => None,
                        })
                        .collect::<Vec<_>>();
                    async move {
                        if files.is_empty() {
                            error.set(Some("请先选择文件".to_string()));
                            return;
                        }
                        busy.set(true);
                        error.set(None);
                        results.set(Vec::new());
                        failed.set(Vec::new());
                        let mut ok = Vec::new();
                        let mut bad = Vec::new();
                        for file in files.iter() {
                            let name = file.name();
                            match file.read_string().await {
                                Ok(content) => {
                                    match admin_import_markdown(name.clone(), content).await {
                                        Ok(result) => ok.push(result),
                                        Err(err) => {
                                            bad.push(format!("{name}：{}", friendly_message(&err)))
                                        }
                                    }
                                }
                                Err(_) => bad.push(format!("{name}：读取失败")),
                            }
                        }
                        results.set(ok);
                        failed.set(bad);
                        busy.set(false);
                    }
                },
                div { class: "form-field",
                    label { for: "import-files", "Markdown 文件" }
                    input {
                        id: "import-files",
                        name: "files",
                        r#type: "file",
                        accept: ".md,.markdown,text/markdown",
                        multiple: true,
                    }
                }
                button { class: "btn btn-primary", type: "submit", disabled: busy,
                    if busy() { "导入中…" } else { "导入" }
                }
            }
            {results_block}
        }
    }
}
