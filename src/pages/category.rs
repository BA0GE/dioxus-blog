//! 分类文章页。

use dioxus::prelude::*;

use crate::app::decode_path_segment;
use crate::pages::listing::ArticleListing;

/// 分类页：按分类 slug 过滤已发布文章。
#[component]
pub fn Category(slug: String, page: Option<u32>) -> Element {
    // 路由不会自动解码 percent-encoded 路径段，这里手动解码。
    let slug = decode_path_segment(&slug);
    let heading_slug = slug.clone();
    rsx! {
        ArticleListing {
            page,
            category: Some(slug),
            tag: None,
            heading_slug: Some(heading_slug),
        }
    }
}
