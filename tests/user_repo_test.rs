//! 用户数据访问与会话存储测试（内存数据库）。

use chrono::Utc;
use dioxus_blog::application::{auth, user};
use dioxus_blog::domain::user::Role;
use dioxus_blog::infrastructure::db;
#[allow(unused_imports)]
use dioxus_blog::infrastructure::db::ts_encode;

async fn setup() -> db::Db {
    db::in_memory_pool().await.unwrap()
}

#[tokio::test]
async fn insert_and_fetch_user() {
    let pool = setup().await;
    let hash = dioxus_blog::infrastructure::auth::hash_password("password1").unwrap();

    let created = user::insert(
        &pool,
        "alice",
        "alice@example.com",
        &hash,
        "Alice",
        Role::User,
        Utc::now(),
    )
    .await
    .unwrap();
    assert!(created.id > 0);
    assert_eq!(created.username, "alice");
    assert!(!created.is_admin());

    let by_id = user::fetch_by_id(&pool, created.id).await.unwrap();
    assert!(by_id.is_some());

    let by_username = user::fetch_by_username(&pool, "alice").await.unwrap();
    assert_eq!(by_username.map(|u| u.id), Some(created.id));

    let by_email = user::fetch_by_email(&pool, "alice@example.com")
        .await
        .unwrap();
    assert!(by_email.is_some());
    // fetch_by_email 是精确匹配，大写形式不命中（存储时已统一小写）。
    let by_email_upper = user::fetch_by_email(&pool, "ALICE@example.com")
        .await
        .unwrap();
    assert!(by_email_upper.is_none());

    let by_identifier = user::fetch_by_identifier(&pool, "alice").await.unwrap();
    assert_eq!(by_identifier.map(|u| u.id), Some(created.id));

    assert_eq!(user::count(&pool).await.unwrap(), 1);
}

#[tokio::test]
async fn fetch_missing_returns_none() {
    let pool = setup().await;
    assert!(user::fetch_by_id(&pool, 999).await.unwrap().is_none());
    assert!(user::fetch_by_username(&pool, "ghost")
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn update_profile_persists() {
    let pool = setup().await;
    let hash = dioxus_blog::infrastructure::auth::hash_password("password1").unwrap();
    let created = user::insert(
        &pool,
        "bob",
        "bob@example.com",
        &hash,
        "Bob",
        Role::User,
        Utc::now(),
    )
    .await
    .unwrap();

    let updated = user::update_profile(&pool, created.id, "New Name", "hello", None)
        .await
        .unwrap();
    assert_eq!(updated.display_name, "New Name");
    assert_eq!(updated.bio, "hello");
    assert_eq!(updated.username, "bob");

    // 头像更新
    let with_avatar = user::update_profile(
        &pool,
        created.id,
        "New Name",
        "hello",
        Some("/uploads/a.png"),
    )
    .await
    .unwrap();
    assert_eq!(with_avatar.avatar_path.as_deref(), Some("/uploads/a.png"));
}

#[tokio::test]
async fn session_lookup_and_expiry() {
    let pool = setup().await;
    let hash = dioxus_blog::infrastructure::auth::hash_password("password1").unwrap();
    let created = user::insert(
        &pool,
        "carol",
        "carol@example.com",
        &hash,
        "Carol",
        Role::User,
        Utc::now(),
    )
    .await
    .unwrap();

    // 手动插入一条有效会话。
    let token = dioxus_blog::infrastructure::auth::new_session_token();
    let now = Utc::now();
    sqlx::query(
        "INSERT INTO sessions (token, user_id, expires_at, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(&token)
    .bind(created.id)
    .bind(ts_encode(&(now + chrono::Duration::days(1))))
    .bind(ts_encode(&now))
    .execute(&pool)
    .await
    .unwrap();

    let found = auth::user_from_token(&pool, &token).await.unwrap();
    assert_eq!(found.map(|u| u.id), Some(created.id));

    // 未知 token。
    assert!(auth::user_from_token(&pool, "unknown")
        .await
        .unwrap()
        .is_none());

    // 过期会话。
    sqlx::query(
        "INSERT INTO sessions (token, user_id, expires_at, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind("expired-token")
    .bind(created.id)
    .bind(ts_encode(&(now - chrono::Duration::days(1))))
    .bind(ts_encode(&now))
    .execute(&pool)
    .await
    .unwrap();
    assert!(auth::user_from_token(&pool, "expired-token")
        .await
        .unwrap()
        .is_none());

    // 清理过期会话。
    auth::purge_expired_sessions(&pool).await.unwrap();
    let remaining: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining.0, 1);
}

#[tokio::test]
async fn seed_admin_creates_admin_only_once() {
    std::env::set_var("ADMIN_USERNAME", "root");
    std::env::set_var("ADMIN_PASSWORD", "root-password");

    let pool = setup().await;

    // 用户表为空 => 创建管理员。
    let seeded = auth::seed_admin(&pool).await.unwrap();
    assert!(seeded);
    let root = user::fetch_by_username(&pool, "root")
        .await
        .unwrap()
        .unwrap();
    assert!(root.is_admin());
    assert_eq!(root.email, "root@localhost");

    // 已有用户 => 不再种子。
    assert!(!auth::seed_admin(&pool).await.unwrap());
    assert_eq!(user::count(&pool).await.unwrap(), 1);
}

#[tokio::test]
async fn invalid_role_rejected_by_check_constraint() {
    let pool = setup().await;
    let result = sqlx::query(
        "INSERT INTO users (username, email, password_hash, display_name, bio, avatar_path, role, created_at)
         VALUES ('eve', 'eve@example.com', 'h', 'Eve', '', NULL, 'root', ?)",
    )
    .bind(ts_encode(&Utc::now()))
    .execute(&pool)
    .await;
    assert!(matches!(result, Err(sqlx::Error::Database(_))));
}
