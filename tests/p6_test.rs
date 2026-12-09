//! P6 测试：RSS、阅读量、文章目录。

use chrono::Utc;
use dioxus_blog::application::{article, rss, user};
use dioxus_blog::domain::article::{extract_headings, ArticleStatus, SaveArticleInput};
use dioxus_blog::domain::user::Role;
use dioxus_blog::infrastructure::db;

async fn setup() -> (db::Db, i64) {
    let pool = db::in_memory_pool().await.unwrap();
    let hash = dioxus_blog::infrastructure::auth::hash_password("password1").unwrap();
    let author = user::insert(
        &pool,
        "blogger",
        "blogger@example.com",
        &hash,
        "Blogger",
        Role::Admin,
        Utc::now(),
    )
    .await
    .unwrap();
    (pool, author.id)
}

async fn save(pool: &db::Db, author_id: i64, title: &str, status: ArticleStatus) -> i64 {
    let saved = article::save_article(
        pool,
        &SaveArticleInput {
            id: None,
            title: title.to_string(),
            summary: String::new(),
            content_md: "# 标题\n\n正文。\n".to_string(),
            cover_path: None,
            category_id: None,
            tag_names: vec![],
            publish_at: None,
            status,
            author_id,
        },
    )
    .await
    .unwrap();
    saved.id
}

#[tokio::test]
async fn rss_feed_contains_published_only_and_escapes() {
    let (pool, author) = setup().await;
    save(&pool, author, "公开文章", ArticleStatus::Published).await;
    save(&pool, author, "草稿文章", ArticleStatus::Draft).await;
    save(&pool, author, "A & B <test>", ArticleStatus::Published).await;

    let xml = rss::build_feed(&pool, "http://example.com/").await.unwrap();

    assert!(xml.starts_with("<?xml version=\"1.0\""));
    assert!(xml.contains("<rss version=\"2.0\">"));
    // 站点链接去除尾部斜杠。
    assert!(xml.contains("<link>http://example.com</link>"));
    // 仅已发布文章。
    assert!(xml.contains("公开文章"));
    assert!(!xml.contains("草稿文章"));
    // XML 转义。
    assert!(xml.contains("A &amp; B &lt;test&gt;"));
    // 每条 item 带 permalink guid。
    assert!(xml.contains("<guid isPermaLink=\"true\">"));
    assert!(xml.contains("</rss>"));
}

#[tokio::test]
async fn view_count_increments_on_public_detail() {
    let (pool, author) = setup().await;
    let id = save(&pool, author, "计数文章", ArticleStatus::Published).await;

    let first = article::get_public_detail(&pool, id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(first.view_count, 1);
    let second = article::get_public_detail(&pool, id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(second.view_count, 2);

    // 草稿不计阅读量（公开详情对访客不可见）。
    let draft_id = save(&pool, author, "草稿", ArticleStatus::Draft).await;
    let guest = article::get_public_detail(&pool, draft_id).await.unwrap();
    assert!(guest.is_none());
}

#[test]
fn extract_headings_from_rendered_html() {
    let markdown = "# 主标题\n\n## 小节一\n\n正文。\n\n### 小节一之甲\n\n### 小节一之乙\n";
    let html = dioxus_blog::infrastructure::markdown::render_markdown(markdown);
    let headings = extract_headings(&html);

    assert_eq!(headings.len(), 4);
    assert_eq!(headings[0].level, 1);
    assert_eq!(headings[0].text, "主标题");
    assert_eq!(headings[1].level, 2);
    assert_eq!(headings[1].text, "小节一");
    assert_eq!(headings[2].text, "小节一之甲");
    assert_eq!(headings[3].text, "小节一之乙");

    // id 非空且唯一。
    let ids: Vec<&str> = headings.iter().map(|h| h.id.as_str()).collect();
    assert!(ids.iter().all(|id| !id.is_empty()));
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len());

    // 无标题 HTML => 空。
    assert!(extract_headings("<p>只有段落</p>").is_empty());
}
