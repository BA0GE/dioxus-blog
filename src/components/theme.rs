//! 主题系统（深色模式 + 多主题）。
//!
//! 主题集合：`light` / `dark` / `sepia` / `auto`（跟随系统）。
//! 用户选择写入 localStorage（键 `blog-theme`）并同步到
//! `<html data-theme>`；`auto` 时按 `prefers-color-scheme` 解析。
//! App 头部有一段内联脚本在首屏前应用主题，避免闪烁。
//! 新主题只需：加入 [`THEMES`]、补 CSS 变量块、补图标。

use dioxus::prelude::*;

/// localStorage 键名（与 App 头部内联脚本一致）。
pub const STORAGE_KEY: &str = "blog-theme";

/// 全部主题（按切换顺序循环）。
pub const THEMES: [&str; 4] = ["light", "dark", "sepia", "auto"];

/// App 头部内联脚本：首屏前应用主题，避免闪烁。
pub const INIT_SCRIPT: &str = r#"(function(){try{var t=localStorage.getItem("blog-theme");if(["light","dark","sepia","auto"].indexOf(t)<0){t="auto";}var e=t;if(e==="auto"){e=window.matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";}document.documentElement.setAttribute("data-theme",e);}catch(e){}})();"#;

/// 主题切换按钮（循环切换主题）。
#[component]
pub fn ThemeToggle() -> Element {
    let mut saved = use_signal(read_saved);
    let icon = icon_of(&saved());
    let label = format!("当前主题：{}（点击切换）", label_of(&saved()));

    rsx! {
        button {
            class: "theme-toggle",
            r#type: "button",
            "aria-label": label,
            onclick: move |_| {
                let next = next_theme(&saved());
                saved.set(next.to_string());
                write_theme(next);
            },
            "{icon}",
        }
    }
}

/// 下一个主题（循环）。
pub fn next_theme(current: &str) -> &'static str {
    let index = THEMES
        .iter()
        .position(|theme| *theme == current)
        .unwrap_or(0);
    THEMES[(index + 1) % THEMES.len()]
}

/// 读取已保存主题（默认 auto：跟随系统）。
pub fn read_saved() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(value) = storage().and_then(|s| s.get_item(STORAGE_KEY).ok().flatten()) {
            if THEMES.contains(&value.as_str()) {
                return value;
            }
        }
    }
    "auto".to_string()
}

/// 主题图标。
pub fn icon_of(theme: &str) -> &'static str {
    match theme {
        "dark" => "🌙",
        "sepia" => "📜",
        "auto" => "💻",
        _ => "☀️",
    }
}

/// 主题名称。
pub fn label_of(theme: &str) -> &'static str {
    match theme {
        "dark" => "深色",
        "sepia" => "护眼",
        "auto" => "跟随系统",
        _ => "浅色",
    }
}

/// 写入主题：保存用户选择 + 应用生效主题。
#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
fn write_theme(saved: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(storage) = storage() {
            let _ = storage.set_item(STORAGE_KEY, saved);
        }
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(element) = doc.document_element() {
                let effective = if saved == "auto" {
                    if prefers_dark() {
                        "dark"
                    } else {
                        "light"
                    }
                } else {
                    saved
                };
                let _ = element.set_attribute("data-theme", effective);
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
