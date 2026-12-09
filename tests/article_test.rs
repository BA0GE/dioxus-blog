//! 文章领域与应用服务测试。

use chrono::Utc;
use dioxus_blog::application::{article, taxonomy, user};
use dioxus_blog::domain::article::{
    derive_summary, validate_summary, validate_title, ArticleStatus, SaveArticleInput,
};
use dioxus_blog::domain::user::Role;
use dioxus_blog::error::AppError;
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

fn input(author_id: i64, id: Option<i64>, title: &str, status: ArticleStatus) -> SaveArticleInput {
    SaveArticleInput {
        id,
        title: title.to_string(),
        summary: String::new(),
        content_md: "# 标题\n\n正文内容。\n\n```rust\nfn main() {}\n```".to_string(),
        cover_path: None,
        category_id: None,
        tag_names: vec![],
        publish_at: None,
        status,
        author_id,
    }
}

#[test]
fn title_and_summary_validation() {
    assert_eq!(validate_title(" 标题 ").unwrap(), "标题");
    assert!(matches!(validate_title(""), Err(AppError::Validation(_))));
    assert!(matches!(
        validate_title(&"字".repeat(101)),
        Err(AppError::Validation(_))
    ));
    assert!(validate_summary("").is_ok());
    assert!(matches!(
        validate_summary(&"字".repeat(201)),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn derive_summary_skips_markdown_syntax() {
    let summary = derive_summary("# 大标题\n\n第一段正文。\n\n```rust\ncode\n```\n\n> 引用\n");
    assert!(summary.contains("第一段正文。"));
    assert!(!summary.contains("大标题"));
    assert!(!summary.contains("code"));
    assert!(!summary.contains("引用"));
}

#[test]
fn derive_summary_truncates() {
    let long = "字".repeat(200);
    let summary = derive_summary(&long);
    assert!(summary.ends_with('…'));
    assert!(summary.chars().count() <= 121);
}

#[test]
fn status_parse() {
    assert_eq!(ArticleStatus::parse("draft"), Some(ArticleStatus::Draft));
    assert_eq!(
        ArticleStatus::parse("published"),
        Some(ArticleStatus::Published)
    );
    assert_eq!(ArticleStatus::parse("x"), None);
    assert!(ArticleStatus::Published.is_published());
    assert!(!ArticleStatus::Draft.is_published());
}

#[tokio::test]
async fn save_create_and_update_article() {
    let (pool, author_id) = setup().await;

    // 创建草稿。
    let created = article::save_article(
        &pool,
        &input(author_id, None, "第一篇文章", ArticleStatus::Draft),
    )
    .await
    .unwrap();
    assert_eq!(created.status, ArticleStatus::Draft);
    assert!(created.published_at.is_none());
    // 摘要为空 => 自动派生。
    assert!(!created.summary.is_empty());

    // 更新为发布。
    let updated = article::save_article(
        &pool,
        &input(
            author_id,
            Some(created.id),
            "第一篇文章（修订）",
            ArticleStatus::Published,
        ),
    )
    .await
    .unwrap();
    assert_eq!(updated.title, "第一篇文章（修订）");
    assert_eq!(updated.status, ArticleStatus::Published);
    assert!(updated.published_at.is_some());

    // 再次取消发布：保留原发布时间。
    let first_publish = updated.published_at.unwrap();
    let unpublished = article::save_article(
        &pool,
        &input(
            author_id,
            Some(created.id),
            "第一篇文章（修订）",
            ArticleStatus::Draft,
        ),
    )
    .await
    .unwrap();
    assert_eq!(unpublished.status, ArticleStatus::Draft);
    assert_eq!(unpublished.published_at, Some(first_publish));

    // 空正文 => Validation。
    let mut empty = input(author_id, None, "空文章", ArticleStatus::Draft);
    empty.content_md = "   ".to_string();
    assert!(matches!(
        article::save_article(&pool, &empty).await,
        Err(AppError::Validation(_))
    ));

    // 更新不存在的文章 => NotFound。
    let mut missing = input(author_id, Some(999), "幽灵", ArticleStatus::Draft);
    missing.content_md = "内容".to_string();
    assert!(matches!(
        article::save_article(&pool, &missing).await,
        Err(AppError::NotFound(_))
    ));
}

#[tokio::test]
async fn save_article_with_category_and_tags() {
    let (pool, author_id) = setup().await;
    let category = taxonomy::create_category(&pool, "技术").await.unwrap();

    let mut save = input(author_id, None, "带分类标签", ArticleStatus::Published);
    save.category_id = Some(category.id);
    save.tag_names = vec!["rust".to_string(), "web".to_string(), "rust".to_string()];

    let saved = article::save_article(&pool, &save).await.unwrap();
    assert_eq!(saved.category_id, Some(category.id));

    let detail = article::get_detail(&pool, saved.id).await.unwrap().unwrap();
    assert_eq!(detail.category.as_ref().unwrap().name, "技术");
    assert_eq!(detail.tags.len(), 2); // rust + web（重复去重）

    // 不存在的分类 => Validation。
    let mut bad = input(author_id, None, "坏分类", ArticleStatus::Draft);
    bad.category_id = Some(999);
    assert!(matches!(
        article::save_article(&pool, &bad).await,
        Err(AppError::Validation(_))
    ));
}

#[tokio::test]
async fn list_published_pagination_and_filters() {
    let (pool, author_id) = setup().await;
    let category = taxonomy::create_category(&pool, "前端").await.unwrap();
    let tag = taxonomy::create_tag(&pool, "dioxus").await.unwrap();

    // 3 篇已发布 + 1 篇草稿。
    for i in 0..3 {
        let mut save = input(
            author_id,
            None,
            &format!("文章 {i}"),
            ArticleStatus::Published,
        );
        save.category_id = Some(category.id);
        save.tag_names = vec!["dioxus".to_string()];
        article::save_article(&pool, &save).await.unwrap();
    }
    article::save_article(&pool, &input(author_id, None, "草稿", ArticleStatus::Draft))
        .await
        .unwrap();

    // 全量列表：只含已发布。
    let page = article::list_published(&pool, 1, None, None).await.unwrap();
    assert_eq!(page.items.len(), 3);
    assert_eq!(page.total, 3);
    assert_eq!(page.total_pages, 1);
    // 发布时间倒序。
    assert!(page.items[0].published_at >= page.items[1].published_at);

    // 分类过滤。
    let by_category = article::list_published(&pool, 1, Some("前端"), None)
        .await
        .unwrap();
    assert_eq!(by_category.items.len(), 3);

    let by_unknown_category = article::list_published(&pool, 1, Some("nope"), None)
        .await
        .unwrap();
    assert_eq!(by_unknown_category.items.len(), 0);

    // 标签过滤。
    let by_tag = article::list_published(&pool, 1, None, Some(&tag.slug))
        .await
        .unwrap();
    assert_eq!(by_tag.items.len(), 3);

    // 页码钳制。
    let clamped = article::list_published(&pool, 99, None, None)
        .await
        .unwrap();
    assert_eq!(clamped.page, 1);

    // 分页大小：插入 12 篇 => 2 页。
    for i in 3..15 {
        let mut save = input(
            author_id,
            None,
            &format!("文章 {i}"),
            ArticleStatus::Published,
        );
        save.category_id = Some(category.id);
        article::save_article(&pool, &save).await.unwrap();
    }
    let paged = article::list_published(&pool, 2, None, None).await.unwrap();
    assert_eq!(paged.total, 15);
    assert_eq!(paged.total_pages, 2);
    assert_eq!(paged.items.len(), 5);
}

#[tokio::test]
async fn admin_list_and_stats() {
    let (pool, author_id) = setup().await;

    article::save_article(
        &pool,
        &input(author_id, None, "公开文", ArticleStatus::Published),
    )
    .await
    .unwrap();
    article::save_article(
        &pool,
        &input(author_id, None, "草稿文", ArticleStatus::Draft),
    )
    .await
    .unwrap();

    let all = article::admin_list(&pool, None, None, 1).await.unwrap();
    assert_eq!(all.total, 2);

    let drafts = article::admin_list(&pool, Some(ArticleStatus::Draft), None, 1)
        .await
        .unwrap();
    assert_eq!(drafts.total, 1);
    assert_eq!(drafts.items[0].title, "草稿文");

    let (total, published) = article::count_articles(&pool).await.unwrap();
    assert_eq!((total, published), (2, 1));
}

#[tokio::test]
async fn get_public_detail_gates_drafts() {
    let (pool, author_id) = setup().await;

    let draft = article::save_article(
        &pool,
        &input(author_id, None, "草稿详情", ArticleStatus::Draft),
    )
    .await
    .unwrap();
    let published = article::save_article(
        &pool,
        &input(author_id, None, "发布详情", ArticleStatus::Published),
    )
    .await
    .unwrap();

    // 无 Cookie 上下文（测试环境）=> 访客视角：草稿不可见。
    let guest_draft = article::get_public_detail(&pool, draft.id).await.unwrap();
    assert!(guest_draft.is_none());

    let guest_published = article::get_public_detail(&pool, published.id)
        .await
        .unwrap();
    assert!(guest_published.is_some());
    // 渲染后的 HTML 包含代码高亮。
    let html = guest_published.unwrap().content_html;
    assert!(html.contains("<pre>"));
    assert!(html.contains("style="));
}

#[tokio::test]
async fn delete_article_removes_tag_links() {
    let (pool, author_id) = setup().await;
    let mut save = input(author_id, None, "待删除", ArticleStatus::Published);
    save.tag_names = vec!["tmp".to_string()];
    let saved = article::save_article(&pool, &save).await.unwrap();

    article::delete_article(&pool, saved.id).await.unwrap();
    assert!(article::get_detail(&pool, saved.id)
        .await
        .unwrap()
        .is_none());

    let err = article::delete_article(&pool, saved.id).await.unwrap_err();
    assert!(matches!(err, AppError::NotFound(_)));

    // 标签保留（只解除关联）。
    assert_eq!(taxonomy::count_tags(&pool).await.unwrap(), 1);
}
