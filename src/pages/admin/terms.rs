//! 管理后台：分类与标签的共享管理器。

use dioxus::prelude::*;
use dioxus_logger::tracing;

use crate::api::{
    admin_create_category, admin_create_tag, admin_delete_category, admin_delete_tag, admin_terms,
    friendly_message, suspend_value,
};
use crate::domain::taxonomy::TermDto;

/// 分类或标签。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermKind {
    /// 分类。
    Category,
    /// 标签。
    Tag,
}

impl TermKind {
    fn label(self) -> &'static str {
        match self {
            TermKind::Category => "分类",
            TermKind::Tag => "标签",
        }
    }
}

/// 分类管理页。
#[component]
pub fn AdminCategories() -> Element {
    rsx! { TermManager { kind: TermKind::Category } }
}

/// 标签管理页。
#[component]
pub fn AdminTags() -> Element {
    rsx! { TermManager { kind: TermKind::Tag } }
}

/// 分类/标签管理器。
#[component]
fn TermManager(kind: TermKind) -> Element {
    let mut refresh = use_signal(|| 0u32);
    let mut confirm_delete: Signal<Option<i64>> = use_signal(|| None);
    let mut new_name = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);

    let terms_resource = use_server_future(move || {
        let _refresh = refresh();
        admin_terms()
    })?;
    let (categories, tags): (Vec<TermDto>, Vec<TermDto>) = suspend_value(&terms_resource)?;
    let terms: Vec<TermDto> = match kind {
        TermKind::Category => categories,
        TermKind::Tag => tags,
    };

    let status_block: Element = match error() {
        Some(message) => rsx! { p { class: "form-error", role: "alert", "{message}" } },
        None => rsx! {},
    };

    let create = move || async move {
        let name = new_name();
        if name.trim().is_empty() {
            return;
        }
        busy.set(true);
        error.set(None);
        let result = match kind {
            TermKind::Category => admin_create_category(name).await,
            TermKind::Tag => admin_create_tag(name).await,
        };
        match result {
            Ok(_) => {
                new_name.set(String::new());
                refresh.with_mut(|v| *v += 1);
            }
            Err(err) => error.set(Some(friendly_message(&err))),
        }
        busy.set(false);
    };

    let list: Element = if terms.is_empty() {
        rsx! { p { class: "empty-state", "还没有{kind.label()}。" } }
    } else {
        let items: Vec<(i64, TermDto)> = terms.iter().map(|term| (term.id, term.clone())).collect();
        rsx! {
            ul { class: "term-list",
                for (term_id, term) in items {
                    li {
                        span { class: "term-list-name", "{term.name}" }
                        code { class: "term-list-slug", "/{term.slug}" }
                        if confirm_delete() == Some(term_id) {
                            button {
                                class: "btn btn-sm btn-danger",
                                onclick: move |_| async move {
                                    let result = match kind {
                                        TermKind::Category => admin_delete_category(term_id).await,
                                        TermKind::Tag => admin_delete_tag(term_id).await,
                                    };
                                    match result {
                                        Ok(()) => refresh.with_mut(|v| *v += 1),
                                        Err(err) => tracing::warn!("delete term failed: {err}"),
                                    }
                                    confirm_delete.set(None);
                                },
                                "确认删除"
                            }
                            button {
                                class: "btn btn-sm",
                                onclick: move |_| confirm_delete.set(None),
                                "取消"
                            }
                        } else {
                            button {
                                class: "btn btn-sm btn-danger",
                                onclick: move |_| confirm_delete.set(Some(term_id)),
                                "删除"
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "admin-terms",
            h1 { "{kind.label()}管理" }
            {status_block}
            form {
                class: "term-create-form",
                onsubmit: move |evt| {
                    evt.prevent_default();
                    create()
                },
                div { class: "form-field",
                    label { for: "term-name", "{kind.label()}名称" }
                    input {
                        id: "term-name",
                        value: new_name,
                        oninput: move |evt| new_name.set(evt.value()),
                        maxlength: 40,
                        required: true,
                    }
                }
                button { class: "btn btn-primary", type: "submit", disabled: busy,
                    if busy() { "创建中…" } else { "创建{kind.label()}" }
                }
            }
            {list}
        }
    }
}
