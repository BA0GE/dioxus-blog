//! 用户数据访问。

use chrono::{DateTime, Utc};
use sqlx::FromRow;

use crate::domain::user::{Role, User, UserAdminPageDto, UserDto};
use crate::error::AppError;
use crate::infrastructure::db::Db;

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
    pub created_at: DateTime<Utc>,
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
            created_at: self.created_at,
        })
    }
}

/// 按 ID 查询用户。
pub async fn fetch_by_id(pool: &Db, id: i64) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at
         FROM users WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
}

/// 按用户名查询用户。
pub async fn fetch_by_username(pool: &Db, username: &str) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at
         FROM users WHERE username = ?",
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
}

/// 按邮箱查询用户。
pub async fn fetch_by_email(pool: &Db, email: &str) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at
         FROM users WHERE email = ?",
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
}

/// 按用户名或邮箱查询用户（登录用）。
pub async fn fetch_by_identifier(pool: &Db, identifier: &str) -> Result<Option<User>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at
         FROM users WHERE username = ? OR email = ? LIMIT 1",
    )
    .bind(identifier)
    .bind(identifier)
    .fetch_optional(pool)
    .await?;
    row.map(UserRow::into_user).transpose()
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
               VALUES (?, ?, ?, ?, '', NULL, ?, ?)";
    sqlx::query(sql)
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .bind(display_name)
        .bind(role.as_str())
        .bind(now)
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
    sqlx::query("UPDATE users SET display_name = ?, bio = ?, avatar_path = ? WHERE id = ?")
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
        "SELECT id, username, email, password_hash, display_name, bio, avatar_path, role, created_at
         FROM users
         ORDER BY id ASC
         LIMIT ? OFFSET ?",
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
