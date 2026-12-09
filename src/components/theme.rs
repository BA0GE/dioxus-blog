//! 主题切换（深色模式）。
//!
//! 偏好写入 localStorage（键 `blog-theme`），并同步到
//! `<html data-theme>`；默认跟随系统 `prefers-color-scheme`。
//! App 头部有一段内联脚本在首屏前应用主题，避免闪烁。

use dioxus::prelude::*;

/// localStorage 键名（与 App 头部内联脚本一致）。
pub const STORAGE_KEY: &str = "blog-theme";

/// App 头部内联脚本：首屏前应用主题，避免闪烁。
pub const INIT_SCRIPT: &str = r#"(function(){try{var t=localStorage.getItem("blog-theme");if(t!=="dark"&&t!=="light"){t=window.matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";}document.documentElement.setAttribute("data-theme",t);}catch(e){}})();"#;

/// 主题切换按钮。
#[component]
pub fn ThemeToggle() -> Element {
    let mut theme = use_signal(read_theme);
    let icon = if theme() == "dark" { "☀️" } else { "🌙" };
    let label = if theme() == "dark" {
        "切换到浅色模式"
    } else {
        "切换到深色模式"
    };

    rsx! {
        button {
            class: "theme-toggle",
            r#type: "button",
            "aria-label": label,
            onclick: move |_| {
                let next = if theme() == "dark" {
                    "light".to_string()
                } else {
                    "dark".to_string()
                };
                write_theme(&next);
                theme.set(next);
            },
            "{icon}",
        }
    }
}

/// 读取已保存主题；无保存时跟随系统偏好。
pub fn read_theme() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(value) = storage().and_then(|s| s.get_item(STORAGE_KEY).ok().flatten()) {
            if value == "dark" || value == "light" {
                return value;
            }
        }
        if prefers_dark() {
            return "dark".to_string();
        }
    }
    "light".to_string()
}

/// 写入主题并应用到文档。
#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
fn write_theme(theme: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(storage) = storage() {
            let _ = storage.set_item(STORAGE_KEY, theme);
        }
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(element) = doc.document_element() {
                let _ = element.set_attribute("data-theme", theme);
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(target_arch = "wasm32")]
fn prefers_dark() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok().flatten())
        .map(|media| media.matches())
        .unwrap_or(false)
}
