//! 博客首页：已发布文章列表 + 分类/标签导航 + 分页。

use dioxus::prelude::*;

use crate::pages::listing::ArticleListing;

/// 首页。
#[component]
pub fn Home(page: Option<u32>) -> Element {
    rsx! {
        document::Meta { name: "description", content: "Dioxus Blog — Rust + Dioxus 个人博客：文章、分类标签、评论与点赞。" }
        // 单元素列表包裹：key 变化时重挂载列表
        // （use_server_future 只对信号响应，且 key 仅在列表 diff 中生效）。
        for _ in 0..1 {
            ArticleListing {
                key: "{page:?}",
                page,
                category: None,
                tag: None,
                heading_slug: None,
            }
        }
    }
}
