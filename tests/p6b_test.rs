//! P6b 测试：定时发布、多作者投稿、GitHub OAuth 用户。

use chrono::{DateTime, Duration, Utc};
use dioxus_blog::application::{article, user};
use dioxus_blog::domain::article::{ArticleStatus, SaveArticleInput};
use dioxus_blog::domain::user::{Role, User};
use dioxus_blog::infrastructure::db;

async fn make_user(pool: &db::Db, username: &str, role: Role) -> User {
    let hash = dioxus_blog::infrastructure::auth::hash_password("password1").unwrap();
    user::insert(
        pool,
        username,
        &format!("{username}@example.com"),
        &hash,
        username,
        role,
        Utc::now(),
    )
    .await
    .unwrap()
}

fn save_input(
    title: &str,
    author_id: i64,
    status: ArticleStatus,
    publish_at: Option<DateTime<Utc>>,
) -> SaveArticleInput {
    SaveArticleInput {
        id: None,
        title: title.to_string(),
        summary: String::new(),
        content_md: format!("正文 {title}"),
        cover_path: None,
        category_id: None,
        tag_names: vec![],
        status,
        publish_at,
        author_id,
    }
}

/// 定时文章：发布时间未到 => 公开列表/详情不可见；admin 列表可见且标记 scheduled。
#[tokio::test]
async fn scheduled_article_gated_until_publish_time() {
    let pool = db::in_memory_pool().await.unwrap();
    let author = make_user(&pool, "poster", Role::User).await;

    let future = article::save_article(
        &pool,
        &save_input(
            "future",
            author.id,
            ArticleStatus::Published,
            Some(Utc::now() + Duration::days(1)),
        ),
    )
    .await
    .unwrap();
    let past = article::save_article(
        &pool,
        &save_input(
            "past",
            author.id,
            ArticleStatus::Published,
            Some(Utc::now() - Duration::days(1)),
        ),
    )
    .await
    .unwrap();

    // 公开列表只含 past。
    let page = article::list_published(&pool, 1, None, None).await.unwrap();
    let ids: Vec<i64> = page.items.iter().map(|item| item.id).collect();
    assert!(ids.contains(&past.id));
    assert!(!ids.contains(&future.id));

    // 公开详情：future 不可见。
    assert!(article::get_public_detail(&pool, future.id)
        .await
        .unwrap()
        .is_none());
    assert!(article::get_public_detail(&pool, past.id)
        .await
        .unwrap()
        .is_some());

    // admin 列表：两者可见，future 标记 scheduled。
    let admin = article::admin_list(&pool, None, None, 1).await.unwrap();
    let future_item = admin
        .items
        .iter()
        .find(|item| item.id == future.id)
        .unwrap();
    assert!(future_item.scheduled);
    let past_item = admin.items.iter().find(|item| item.id == past.id).unwrap();
    assert!(!past_item.scheduled);
}

/// 多作者：can_manage 权限矩阵（管理员或作者本人可管理）。
#[tokio::test]
async fn multi_author_permissions() {
    let pool = db::in_memory_pool().await.unwrap();
    let owner = make_user(&pool, "owner", Role::User).await;
    let stranger = make_user(&pool, "stranger", Role::User).await;
    let admin = make_user(&pool, "boss", Role::Admin).await;

    let article_row = article::save_article(
        &pool,
        &save_input("mine", owner.id, ArticleStatus::Draft, None),
    )
    .await
    .unwrap();
    assert_eq!(article_row.author_id, owner.id);

    assert!(article::can_manage(&owner, owner.id));
    assert!(!article::can_manage(&stranger, owner.id));
    assert!(article::can_manage(&admin, owner.id));
    assert!(!article::can_manage(&owner, stranger.id));

    // 作者本人编辑自己的文章。
    let mut edit = save_input("mine-edited", owner.id, ArticleStatus::Published, None);
    edit.id = Some(article_row.id);
    let updated = article::save_article(&pool, &edit).await.unwrap();
    assert_eq!(updated.title, "mine-edited");
    assert_eq!(updated.author_id, owner.id);

    // 按作者过滤列表。
    let by_owner = article::admin_list(&pool, None, Some(owner.id), 1)
        .await
        .unwrap();
    assert_eq!(by_owner.total, 1);
    let by_stranger = article::admin_list(&pool, None, Some(stranger.id), 1)
        .await
        .unwrap();
    assert_eq!(by_stranger.total, 0);
}

/// GitHub 用户 upsert：同 github_id 复用；用户名/邮箱冲突时自动去重。
#[tokio::test]
async fn github_user_upsert_reuse_and_uniqueness() {
    let pool = db::in_memory_pool().await.unwrap();

    let first = user::upsert_github_user(
        &pool,
        "12345",
        "ghuser",
        Some("GH User"),
        Some("gh@example.com"),
        None,
    )
    .await
    .unwrap();
    assert_eq!(first.github_id.as_deref(), Some("12345"));
    assert_eq!(first.role, Role::User);

    // 同一 github_id 再次登录 => 复用同一用户。
    let again = user::upsert_github_user(&pool, "12345", "ghuser", Some("New Name"), None, None)
        .await
        .unwrap();
    assert_eq!(again.id, first.id);

    // 不同 github_id、相同 login/email => 用户名与邮箱去重。
    let second =
        user::upsert_github_user(&pool, "67890", "ghuser", None, Some("gh@example.com"), None)
            .await
            .unwrap();
    assert_ne!(second.id, first.id);
    assert_eq!(second.username, "ghuser-2");
    assert_ne!(second.email, first.email);
}
