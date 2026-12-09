//! 博客首页：已发布文章列表 + 分类/标签导航 + 分页。

use dioxus::prelude::*;

use crate::pages::listing::ArticleListing;

/// 首页。
#[component]
pub fn Home(page: Option<u32>) -> Element {
    rsx! {
        ArticleListing {
            page,
            category: None,
            tag: None,
            heading_slug: None,
        }
    }
}
