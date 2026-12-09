//! 用户数据访问。

use chrono::{DateTime, Utc};
use sqlx::FromRow;

use crate::domain::user::{Role, User, UserAdminPageDto, UserDto};
use crate::error::AppError;
use crate::infrastructure::db::{self, Db};

/// users 表行记录。
#[derive(Clone, Debug, FromRow)]
pub struct UserRow {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_path: Option<String>,
    pub role: String,
    pub created_at: String,
    pub github_id: Option<String>,
}

impl UserRow {
    pub fn into_user(self) -> Result<User, AppError> {
        let role = Role::parse(&self.role).ok_or_else(|| AppError::Internal)?;
        Ok(User {
            id: self.id,
            username: self.username,
            email: self.email,
            password_hash: self.password_hash,
            display_name: self.display_name,
            bio: self.bio,
            avatar_path: self.avatar_path,
            role,
            created_at: db::ts_decode(&self.created_at)?,
            github_id: self.github_id,
        })
    }
}

/// 按 ID 查询用户。
pub async fn fetch_by_id(pool: &Db, id: i64) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at, github_id
         FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
}

/// 按用户名查询用户。
pub async fn fetch_by_username(pool: &Db, username: &str) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at, github_id
         FROM users WHERE username = $1",
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
}

/// 按邮箱查询用户。
pub async fn fetch_by_email(pool: &Db, email: &str) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at, github_id
         FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
}

/// 按用户名或邮箱查询用户（登录用）。
pub async fn fetch_by_identifier(pool: &Db, identifier: &str) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at, github_id
         FROM users WHERE username = $1 OR email = $2 LIMIT 1",
    )
    .bind(identifier)
    .bind(identifier)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
}

/// 按 GitHub ID 查询用户。
pub async fn fetch_by_github_id(pool: &Db, github_id: &str) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at, github_id
         FROM users WHERE github_id = $1",
    )
    .bind(github_id)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
}

/// GitHub OAuth 登录：按 github_id 复用或创建用户。
///
/// 用户名/邮箱冲突时追加数字后缀；密码哈希为随机值
/// （OAuth 用户不走密码登录）。
pub async fn upsert_github_user(
    pool: &Db,
    github_id: &str,
    login: &str,
    display_name: Option<&str>,
    email: Option<&str>,
    avatar_path: Option<&str>,
) -> Result<User, AppError> {
    if let Some(user) = fetch_by_github_id(pool, github_id).await? {
        return Ok(user);
    }

    let base_username = if login.trim().is_empty() {
        "github-user".to_string()
    } else {
        login.trim().to_string()
    };
    let username = unique_username(pool, &base_username).await?;

    let base_email = match email.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value.to_string(),
        None => format!("{base_username}@users.noreply.github.com"),
    };
    let email = unique_email(pool, &base_email).await?;

    let password_hash = dioxus_blog_auth_hash().await?;
    let created = insert(
        pool,
        &username,
        &email,
        &password_hash,
        display_name.unwrap_or(&username),
        Role::User,
        Utc::now(),
    )
    .await?;

    sqlx::query(
        "UPDATE users SET github_id = $1, avatar_path = COALESCE($2, avatar_path) WHERE id = $3",
    )
    .bind(github_id)
    .bind(avatar_path)
    .bind(created.id)
    .execute(pool)
    .await?;

    fetch_by_id(pool, created.id)
        .await?
        .ok_or(AppError::Internal)
}

/// 用户名唯一化（冲突追加 -2、-3…）。
async fn unique_username(pool: &Db, base: &str) -> Result<String, AppError> {
    let mut candidate = base.to_string();
    for suffix in 2..100 {
        let exists: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE username = $1")
            .bind(&candidate)
            .fetch_one(pool)
            .await?;
        if exists.0 == 0 {
            return Ok(candidate);
        }
        candidate = format!("{base}-{suffix}");
    }
    Ok(candidate)
}

/// 邮箱唯一化（冲突追加 +2、+3…）。
async fn unique_email(pool: &Db, base: &str) -> Result<String, AppError> {
    let mut candidate = base.to_string();
    for suffix in 2..100 {
        let exists: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE email = $1")
            .bind(&candidate)
            .fetch_one(pool)
            .await?;
        if exists.0 == 0 {
            return Ok(candidate);
        }
        let (local, domain) = base.split_once('@').unwrap_or((base, ""));
        candidate = format!("{local}+{suffix}@{domain}");
    }
    Ok(candidate)
}

/// OAuth 用户的随机密码哈希。
async fn dioxus_blog_auth_hash() -> Result<String, AppError> {
    let token = uuid::Uuid::new_v4().to_string();
    crate::infrastructure::auth::hash_password(&token)
}

/// 插入新用户，返回完整用户记录。
#[allow(clippy::too_many_arguments)]
pub async fn insert(
    pool: &Db,
    username: &str,
    email: &str,
    password_hash: &str,
    display_name: &str,
    role: Role,
    now: DateTime<Utc>,
) -> Result<User, AppError> {
    let sql = "INSERT INTO users (username, email, password_hash, display_name, bio, avatar_path, role, created_at)
               VALUES ($1, $2, $3, $4, '', NULL, $5, $6)";
    sqlx::query(sql)
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .bind(display_name)
        .bind(role.as_str())
        .bind(db::ts_encode(&now))
        .execute(pool)
        .await?;
    fetch_by_username(pool, username)
        .await?
        .ok_or(AppError::Internal)
}

/// 更新用户资料（昵称、简介、头像）。
pub async fn update_profile(
    pool: &Db,
    user_id: i64,
    display_name: &str,
    bio: &str,
    avatar_path: Option<&str>,
) -> Result<User, AppError> {
    sqlx::query("UPDATE users SET display_name = $1, bio = $2, avatar_path = $3 WHERE id = $4")
        .bind(display_name)
        .bind(bio)
        .bind(avatar_path)
        .bind(user_id)
        .execute(pool)
        .await?;
    fetch_by_id(pool, user_id).await?.ok_or(AppError::Internal)
}

/// 用户总数。
pub async fn count(pool: &Db) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// 管理后台分页大小。
const PAGE_SIZE: i64 = 10;

/// 管理后台用户列表（按注册时间正序，分页）。
pub async fn admin_list(pool: &Db, page: u32) -> Result<UserAdminPageDto, AppError> {
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;

    let page_size = PAGE_SIZE.max(1) as u32;
    let total_pages = if total.0 == 0 {
        0
    } else {
        ((total.0 + PAGE_SIZE - 1) / PAGE_SIZE) as u32
    };
    let page = page.clamp(1, total_pages.max(1));
    let offset = ((page - 1) as i64) * PAGE_SIZE;

    let rows = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at, github_id
         FROM users
         ORDER BY id ASC
         LIMIT $1 OFFSET $2",
    )
    .bind(PAGE_SIZE)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(UserDto::from(&row.into_user()?));
    }

    Ok(UserAdminPageDto {
        items,
        total: total.0,
        page,
        page_size,
        total_pages,
    })
}
