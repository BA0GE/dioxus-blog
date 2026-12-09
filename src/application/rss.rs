//! RSS feed 生成。
//!
//! 输出 RSS 2.0：频道信息 + 最近已发布文章（最多 [`FEED_LIMIT`] 条）。

use crate::application::article;
use crate::error::AppError;
use crate::infrastructure::db;

/// Feed 文章条数上限。
const FEED_LIMIT: usize = 20;

/// 生成 RSS 2.0 XML。
pub async fn build_feed(pool: &db::Db, site_url: &str) -> Result<String, AppError> {
    let first = article::list_published(pool, 1, None, None).await?;
    let mut items = first.items;
    if first.total_pages > 1 {
        items.extend(article::list_published(pool, 2, None, None).await?.items);
    }
    items.truncate(FEED_LIMIT);

    let site = site_url.trim_end_matches('/');

    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<rss version=\"2.0\">\n<channel>\n");
    xml.push_str(&format!(
        "<title>Dioxus Blog</title>\n<link>{}</link>\n<description>{}</description>\n",
        escape(site),
        escape("Rust + Dioxus 个人博客"),
    ));
    xml.push_str(&format!(
        "<language>zh-CN</language>\n<lastBuildDate>{}</lastBuildDate>\n",
        chrono::Utc::now().to_rfc2822()
    ));

    for item in &items {
        let link = format!("{site}/post/{}", item.id);
        let pub_date = item
            .published_at
            .map(|date| date.to_rfc2822())
            .unwrap_or_default();
        xml.push_str("<item>\n");
        xml.push_str(&format!("<title>{}</title>\n", escape(&item.title)));
        xml.push_str(&format!("<link>{}</link>\n", escape(&link)));
        xml.push_str(&format!(
            "<guid isPermaLink=\"true\">{}</guid>\n",
            escape(&link)
        ));
        if !pub_date.is_empty() {
            xml.push_str(&format!("<pubDate>{pub_date}</pubDate>\n"));
        }
        if !item.summary.is_empty() {
            xml.push_str(&format!(
                "<description>{}</description>\n",
                escape(&item.summary)
            ));
        }
        for tag in &item.tags {
            xml.push_str(&format!("<category>{}</category>\n", escape(&tag.name)));
        }
        xml.push_str("</item>\n");
    }

    xml.push_str("</channel>\n</rss>\n");
    Ok(xml)
}

/// XML 文本转义。
fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// RSS 响应的 Content-Type。
pub const CONTENT_TYPE: &str = "application/rss+xml; charset=utf-8";
