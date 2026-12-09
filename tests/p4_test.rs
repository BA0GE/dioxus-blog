//! P4 测试：评论、点赞、搜索、Markdown 导入、上传存储。

use chrono::Utc;
use dioxus_blog::application::{article, comment, import, like, taxonomy, user};
use dioxus_blog::domain::article::{ArticleStatus, SaveArticleInput};
use dioxus_blog::domain::comment::validate_content;
use dioxus_blog::domain::user::{Role, User};
use dioxus_blog::error::AppError;
use dioxus_blog::infrastructure::db;

async fn setup() -> (db::Db, User, User) {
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
    let other = user::insert(
        &pool,
        "reader",
        "reader@example.com",
        &hash,
        "Reader",
        Role::User,
        Utc::now(),
    )
    .await
    .unwrap();
    (pool, author, other)
}

async fn publish(pool: &db::Db, author_id: i64, title: &str, content: &str) -> i64 {
    let saved = article::save_article(
        pool,
        &SaveArticleInput {
            id: None,
            title: title.to_string(),
            summary: String::new(),
            content_md: content.to_string(),
            cover_path: None,
            category_id: None,
            tag_names: vec![],
            publish_at: None,
            status: ArticleStatus::Published,
            author_id,
        },
    )
    .await
    .unwrap();
    saved.id
}

// ---------- 评论 ----------

#[test]
fn comment_content_validation() {
    assert_eq!(validate_content(" 好文章 ").unwrap(), "好文章");
    assert!(matches!(validate_content(""), Err(AppError::Validation(_))));
    assert!(matches!(
        validate_content(&"字".repeat(1001)),
        Err(AppError::Validation(_))
    ));
}

#[tokio::test]
async fn comment_add_list_delete_permissions() {
    let (pool, author, other) = setup().await;
    let article_id = publish(&pool, author.id, "评论测试", "正文").await;

    // 发表评论。
    let first = comment::add(&pool, article_id, &other, "赞!")
        .await
        .unwrap();
    assert_eq!(first.content, "赞!");
    comment::add(&pool, article_id, &author, "谢谢")
        .await
        .unwrap();

    // 列表：正序 + can_delete 标记。
    let list = comment::list_for_article(&pool, article_id, Some(&other))
        .await
        .unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].content, "赞!");
    assert!(list[0].can_delete); // 本人
    assert!(!list[1].can_delete); // 他人（非管理员视角）

    // 管理员可删除任意评论。
    let as_admin_viewer = comment::list_for_article(&pool, article_id, Some(&author))
        .await
        .unwrap();
    assert!(as_admin_viewer.iter().all(|c| c.can_delete));

    // 他人不能删除（用非管理员视角的同一作者）。
    let plain_author = User {
        role: Role::User,
        ..author.clone()
    };
    let err = comment::delete(&pool, first.id, &plain_author)
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::Forbidden));

    // 本人删除。
    comment::delete(&pool, first.id, &other).await.unwrap();
    assert_eq!(comment::count(&pool, article_id).await.unwrap(), 1);

    // 不存在的评论。
    let err = comment::delete(&pool, 999, &author).await.unwrap_err();
    assert!(matches!(err, AppError::NotFound(_)));
}

#[tokio::test]
async fn comment_requires_existing_article() {
    let (pool, _author, other) = setup().await;
    let err = comment::add(&pool, 999, &other, "幽灵文章")
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::NotFound(_)));
}

// ---------- 点赞 ----------

#[tokio::test]
async fn like_toggle_and_count() {
    let (pool, author, other) = setup().await;
    let article_id = publish(&pool, author.id, "点赞测试", "正文").await;

    let state = like::toggle(&pool, article_id, &other).await.unwrap();
    assert!(state.liked);
    assert_eq!(state.count, 1);

    // 再次切换 => 取消。
    let state = like::toggle(&pool, article_id, &other).await.unwrap();
    assert!(!state.liked);
    assert_eq!(state.count, 0);

    // 两个用户各自点赞。
    like::toggle(&pool, article_id, &other).await.unwrap();
    like::toggle(&pool, article_id, &author).await.unwrap();
    assert_eq!(like::count(&pool, article_id).await.unwrap(), 2);
    assert!(like::liked_by(&pool, article_id, other.id).await.unwrap());
    assert!(like::liked_by(&pool, article_id, author.id).await.unwrap());

    // 草稿不可点赞。
    let draft = article::save_article(
        &pool,
        &SaveArticleInput {
            id: None,
            title: "草稿".to_string(),
            summary: String::new(),
            content_md: "内容".to_string(),
            cover_path: None,
            category_id: None,
            tag_names: vec![],
            publish_at: None,
            status: ArticleStatus::Draft,
            author_id: author.id,
        },
    )
    .await
    .unwrap();
    let err = like::toggle(&pool, draft.id, &other).await.unwrap_err();
    assert!(matches!(err, AppError::Validation(_)));

    // 不存在的文章。
    let err = like::toggle(&pool, 999, &other).await.unwrap_err();
    assert!(matches!(err, AppError::NotFound(_)));
}

// ---------- 搜索 ----------

#[tokio::test]
async fn search_matches_title_and_content() {
    let (pool, author, _other) = setup().await;
    publish(&pool, author.id, "Rust 入门", "所有权与借用。").await;
    publish(&pool, author.id, "Dioxus 实战", "全栈框架体验。").await;
    // 草稿不可搜到。
    article::save_article(
        &pool,
        &SaveArticleInput {
            id: None,
            title: "隐藏草稿".to_string(),
            summary: String::new(),
            content_md: "rust 关键词".to_string(),
            cover_path: None,
            category_id: None,
            tag_names: vec![],
            publish_at: None,
            status: ArticleStatus::Draft,
            author_id: author.id,
        },
    )
    .await
    .unwrap();

    // 标题命中。
    let by_title = article::search(&pool, "Rust", 1).await.unwrap();
    assert_eq!(by_title.total, 1);
    assert_eq!(by_title.items[0].title, "Rust 入门");

    // 正文命中。
    let by_content = article::search(&pool, "借用", 1).await.unwrap();
    assert_eq!(by_content.total, 1);

    // 无结果。
    let none = article::search(&pool, "不存在的词", 1).await.unwrap();
    assert_eq!(none.total, 0);
    assert_eq!(none.total_pages, 0);

    // 页码钳制。
    let clamped = article::search(&pool, "Rust", 99).await.unwrap();
    assert_eq!(clamped.page, 1);
}

// ---------- Markdown 导入 ----------

#[test]
fn import_parse_front_matter() {
    let content = "---\ntitle: \"带元数据\"\nsummary: 摘要\ntags: [rust, web]\ncategory: 技术\ndate: 2026-01-01\n---\n\n# 正文标题\n\n内容。\n";
    let imported = import::parse_markdown_file("post.md", content).unwrap();
    assert_eq!(imported.title, "带元数据");
    assert_eq!(imported.summary, "摘要");
    assert_eq!(imported.tags, vec!["rust", "web"]);
    assert_eq!(imported.category.as_deref(), Some("技术"));
    assert!(imported.content_md.starts_with("# 正文标题"));
}

#[test]
fn import_parse_tags_list_and_commas() {
    let list_form = "---\ntitle: T\ntags:\n  - alpha\n  - beta\n---\n\n正文\n";
    let imported = import::parse_markdown_file("a.md", list_form).unwrap();
    assert_eq!(imported.tags, vec!["alpha", "beta"]);

    let comma_form = "---\ntitle: T\ntags: x, y，z\n---\n\n正文\n";
    let imported = import::parse_markdown_file("b.md", comma_form).unwrap();
    assert_eq!(imported.tags, vec!["x", "y", "z"]);
}

#[test]
fn import_title_fallbacks() {
    // 无 Front Matter => 正文一级标题。
    let imported = import::parse_markdown_file("x.md", "# 标题回退\n\n正文\n").unwrap();
    assert_eq!(imported.title, "标题回退");

    // 都没有 => 文件名。
    let imported = import::parse_markdown_file("my-post.markdown", "正文\n").unwrap();
    assert_eq!(imported.title, "my-post");

    // 空内容。
    assert!(import::parse_markdown_file("e.md", "   ").is_err());

    // 未闭合的 Front Matter => 整体视为正文（标题回退到文件名）。
    let imported = import::parse_markdown_file("u.md", "---\ntitle: X\n\n正文\n").unwrap();
    assert_eq!(imported.title, "u");
}

#[tokio::test]
async fn import_article_creates_draft() {
    let (pool, author, _other) = setup().await;
    taxonomy::create_category(&pool, "技术").await.unwrap();

    let content = "---\ntitle: 导入文章\nsummary: 来自文件\ntags: rust\ncategory: 技术\n---\n\n# 导入\n\n正文内容。\n";
    let result = import::import_article(&pool, author.id, "import.md", content)
        .await
        .unwrap();
    assert_eq!(result.title, "导入文章");
    assert_eq!(result.tag_count, 1);
    assert_eq!(result.category.as_deref(), Some("技术"));

    let detail = article::get_detail(&pool, result.article_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(detail.status, ArticleStatus::Draft);
    assert_eq!(detail.summary, "来自文件");
    assert_eq!(detail.category.as_ref().unwrap().name, "技术");

    // 分类不存在 => 忽略分类但不失败。
    let result = import::import_article(
        &pool,
        author.id,
        "n.md",
        "---\ntitle: 无分类\ncategory: 缺失\n---\n\n正文\n",
    )
    .await
    .unwrap();
    let detail = article::get_detail(&pool, result.article_id)
        .await
        .unwrap()
        .unwrap();
    assert!(detail.category.is_none());
}

// ---------- 上传存储 ----------

#[test]
fn save_upload_validation_and_path() {
    let url = dioxus_blog::infrastructure::storage::save_upload("cover.PNG", b"fakebytes").unwrap();
    assert!(url.starts_with("/uploads/"));
    assert!(url.ends_with(".png")); // 扩展名小写化

    // 不支持的类型。
    let err = dioxus_blog::infrastructure::storage::save_upload("doc.pdf", b"x").unwrap_err();
    assert!(matches!(err, AppError::Validation(_)));

    // 无扩展名。
    assert!(dioxus_blog::infrastructure::storage::save_upload("noext", b"x").is_err());

    // 空内容。
    assert!(dioxus_blog::infrastructure::storage::save_upload("e.png", b"").is_err());

    // 超过 2 MB。
    let big = vec![0u8; 2 * 1024 * 1024 + 1];
    assert!(dioxus_blog::infrastructure::storage::save_upload("big.png", &big).is_err());
}

// ---------- 管理后台列表（P5） ----------

#[tokio::test]
async fn admin_comment_and_user_lists() {
    let (pool, author, other) = setup().await;
    let a1 = publish(&pool, author.id, "文章一", "正文").await;
    let a2 = publish(&pool, author.id, "文章二", "正文").await;
    comment::add(&pool, a1, &other, "第一").await.unwrap();
    comment::add(&pool, a1, &author, "第二").await.unwrap();
    comment::add(&pool, a2, &other, "第三").await.unwrap();

    let page = comment::admin_list(&pool, 1).await.unwrap();
    assert_eq!(page.total, 3);
    // 时间倒序。
    assert!(page.items[0].created_at >= page.items[1].created_at);
    assert!(page.items.iter().all(|c| !c.article_title.is_empty()));

    // 删除文章 => 评论级联删除。
    article::delete_article(&pool, a1).await.unwrap();
    let page = comment::admin_list(&pool, 1).await.unwrap();
    assert_eq!(page.total, 1);

    let users = user::admin_list(&pool, 1).await.unwrap();
    assert_eq!(users.total, 2);
    assert!(users.items.iter().any(|u| u.role.is_admin()));

    // 页码钳制。
    let clamped = user::admin_list(&pool, 99).await.unwrap();
    assert_eq!(clamped.page, 1);
}
