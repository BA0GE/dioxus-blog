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
        // 单元素列表包裹：key 变化时重挂载列表
        // （use_server_future 只对信号响应，且 key 仅在列表 diff 中生效）。
        for _ in 0..1 {
            ArticleListing {
                key: "{slug}|{page:?}",
                page,
                category: Some(slug.clone()),
                tag: None,
                heading_slug: Some(heading_slug.clone()),
            }
        }
    }
}
