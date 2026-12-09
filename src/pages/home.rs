//! 博客首页。
//!
//! P1 阶段为占位页面；P3 阶段接入文章列表与分页。

use dioxus::prelude::*;

/// 首页。
#[component]
pub fn Home() -> Element {
    rsx! {
        section { id: "hero",
            h1 { "Dioxus Blog" }
            p { class: "hero-subtitle", "使用 Rust 与 Dioxus 构建的个人博客系统。" }
        }
        section { id: "article-list",
            p { class: "empty-state", "还没有已发布的文章，敬请期待。" }
        }
    }
}
