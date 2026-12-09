//! 认证用例：注册、登录、退出、Session 与当前用户。
//!
//! Session 存储在服务端（sessions 表），浏览器只持有 HttpOnly Cookie。
//! Cookie 使用 SameSite=Lax，作为基础 CSRF 防护。

use chrono::Utc;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::application::user;
use crate::config;
use crate::domain::user::{
    validate_bio, validate_display_name, validate_email, validate_password, validate_username,
    Role, User, UserDto,
};
use crate::error::AppError;
use crate::infrastructure::{auth, db};

/// 当前请求的 FullstackContext（服务端请求/SSR 期间可用）。
fn context() -> Option<dioxus::fullstack::FullstackContext> {
    dioxus::fullstack::FullstackContext::current()
}

/// 从当前请求 Cookie 中读取 Session Token。
pub fn current_session_token() -> Option<String> {
    let ctx = context()?;
    let cookie_name = &config::current().session_cookie_name;
    let parts = ctx.parts_mut();
    let header = parts.headers.get(dioxus::fullstack::http::header::COOKIE)?;
    let value = header.to_str().ok()?;
    auth::parse_cookie(value, cookie_name)
}

/// 写入一个响应 Cookie。
fn set_cookie(value: String) {
    let Some(ctx) = context() else {
        return;
    };
    let Ok(header_value) = dioxus::fullstack::http::HeaderValue::from_str(&value) else {
        return;
    };
    ctx.add_response_header(dioxus::fullstack::http::header::SET_COOKIE, header_value);
}

fn session_cookie_header(token: &str) -> String {
    auth::session_cookie(
        &config::current().session_cookie_name,
        token,
        auth::SESSION_TTL,
    )
}

/// 创建 Session 记录，返回 Token。
async fn create_session(pool: &db::Db, user_id: i64) -> Result<String, AppError> {
    let token = auth::new_session_token();
    let now = Utc::now();
    let expires_at = now + chrono::Duration::seconds(auth::SESSION_TTL.as_secs() as i64);
    sqlx::query(
        "INSERT INTO sessions (token, user_id, expires_at, created_at) VALUES ($1, $2, $3, $4)",
    )
    .bind(&token)
    .bind(user_id)
    .bind(db::ts_encode(&expires_at))
    .bind(db::ts_encode(&now))
    .execute(pool)
    .await?;
    Ok(token)
}

/// 删除 Session 记录。
async fn delete_session(pool: &db::Db, token: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM sessions WHERE token = $1")
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

/// 清理过期 Session。
pub async fn purge_expired_sessions(pool: &db::Db) -> Result<(), AppError> {
    sqlx::query("DELETE FROM sessions WHERE expires_at < $1")
        .bind(db::ts_encode(&Utc::now()))
        .execute(pool)
        .await?;
    Ok(())
}

/// Token 对应的用户（过期或不存在返回 None）。
pub async fn user_from_token(pool: &db::Db, token: &str) -> Result<Option<User>, AppError> {
    let row: Option<(i64,)> =
        sqlx::query_as("SELECT user_id FROM sessions WHERE token = $1 AND expires_at > $2")
            .bind(token)
            .bind(db::ts_encode(&Utc::now()))
            .fetch_optional(pool)
            .await?;
    match row {
        Some((user_id,)) => user::fetch_by_id(pool, user_id).await,
        None => Ok(None),
    }
}

// ---------- 当前用户缓存 ----------
//
// 每个页面 SSR 都会查询当前用户；用短 TTL 缓存减少重复查询。
// 登录/退出/资料变更时清空缓存保证一致性。

static USER_CACHE: OnceLock<Mutex<HashMap<String, (UserDto, std::time::Instant)>>> =
    OnceLock::new();

/// 缓存有效期。
const USER_CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(30);

fn user_cache() -> &'static Mutex<HashMap<String, (UserDto, std::time::Instant)>> {
    USER_CACHE.get_or_init(Default::default)
}

/// 清空用户缓存（登录/退出/资料变更后调用）。
pub fn invalidate_user_cache() {
    if let Some(cache) = USER_CACHE.get() {
        cache.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

/// 注册新用户并直接登录。
pub async fn register(
    pool: &db::Db,
    username: &str,
    email: &str,
    password: &str,
) -> Result<UserDto, AppError> {
    let username = validate_username(username)?;
    let email = validate_email(email)?;
    let password = validate_password(password)?;

    if user::fetch_by_username(pool, &username).await?.is_some() {
        return Err(AppError::Conflict("用户名已存在".to_string()));
    }
    if user::fetch_by_email(pool, &email).await?.is_some() {
        return Err(AppError::Conflict("邮箱已被注册".to_string()));
    }

    let password_hash = auth::hash_password(&password)?;
    let created = user::insert(
        pool,
        &username,
        &email,
        &password_hash,
        &username,
        Role::User,
        Utc::now(),
    )
    .await?;

    let token = create_session(pool, created.id).await?;
    set_cookie(session_cookie_header(&token));
    invalidate_user_cache();

    Ok(UserDto::from(&created))
}

/// 登录（用户名或邮箱 + 密码），写入 Session Cookie。
pub async fn login(pool: &db::Db, identifier: &str, password: &str) -> Result<UserDto, AppError> {
    let identifier = identifier.trim();
    if identifier.is_empty() {
        return Err(AppError::Validation("请输入用户名或邮箱".to_string()));
    }

    let found = user::fetch_by_identifier(pool, identifier)
        .await?
        .ok_or_else(|| AppError::Validation("用户名或密码错误".to_string()))?;

    if !auth::verify_password(password, &found.password_hash) {
        return Err(AppError::Validation("用户名或密码错误".to_string()));
    }

    let token = create_session(pool, found.id).await?;
    set_cookie(session_cookie_header(&token));
    invalidate_user_cache();

    Ok(UserDto::from(&found))
}

/// 退出登录：删除 Session 记录并清空 Cookie。
pub async fn logout(pool: &db::Db) -> Result<(), AppError> {
    if let Some(token) = current_session_token() {
        delete_session(pool, &token).await?;
    }
    invalidate_user_cache();
    set_cookie(auth::expired_cookie(&config::current().session_cookie_name));
    Ok(())
}

/// 为用户创建 Session 并写入 Cookie（OAuth 回调复用）。
pub async fn start_session(pool: &db::Db, user_id: i64) -> Result<(), AppError> {
    let token = create_session(pool, user_id).await?;
    set_cookie(session_cookie_header(&token));
    invalidate_user_cache();
    Ok(())
}

/// 当前登录用户（读取 Cookie，带短 TTL 缓存）。
pub async fn current_user(pool: &db::Db) -> Result<Option<UserDto>, AppError> {
    let Some(token) = current_session_token() else {
        return Ok(None);
    };

    // 命中未过期缓存直接返回。
    {
        let cache = user_cache().lock().unwrap_or_else(|e| e.into_inner());
        if let Some((dto, cached_at)) = cache.get(&token) {
            if cached_at.elapsed() < USER_CACHE_TTL {
                return Ok(Some(dto.clone()));
            }
        }
    }

    let result = user_from_token(pool, &token)
        .await?
        .map(|u| UserDto::from(&u));
    if let Some(dto) = &result {
        user_cache()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(token, (dto.clone(), std::time::Instant::now()));
    }
    Ok(result)
}

/// 要求已登录，否则 Unauthorized。
pub async fn require_user(pool: &db::Db) -> Result<User, AppError> {
    let Some(token) = current_session_token() else {
        return Err(AppError::Unauthorized);
    };
    user_from_token(pool, &token)
        .await?
        .ok_or(AppError::Unauthorized)
}

/// 要求管理员，否则 Forbidden。
pub async fn require_admin(pool: &db::Db) -> Result<User, AppError> {
    let current = require_user(pool).await?;
    if !current.is_admin() {
        return Err(AppError::Forbidden);
    }
    Ok(current)
}

/// 更新当前用户资料（昵称、简介）。
pub async fn update_profile(
    pool: &db::Db,
    display_name: &str,
    bio: &str,
) -> Result<UserDto, AppError> {
    let current = require_user(pool).await?;
    let display_name = validate_display_name(display_name)?;
    let bio = validate_bio(bio)?;
    let updated = user::update_profile(
        pool,
        current.id,
        &display_name,
        &bio,
        current.avatar_path.as_deref(),
    )
    .await?;
    invalidate_user_cache();
    Ok(UserDto::from(&updated))
}

/// 初始管理员种子：用户表为空且配置了 ADMIN_USERNAME/ADMIN_PASSWORD 时创建管理员。
///
/// 返回是否执行了种子。
pub async fn seed_admin(pool: &db::Db) -> Result<bool, AppError> {
    let cfg = config::current();
    let (Some(username), Some(password)) =
        (cfg.admin_username.as_deref(), cfg.admin_password.as_deref())
    else {
        return Ok(false);
    };

    if user::count(pool).await? > 0 {
        return Ok(false);
    }

    let username = validate_username(username)?;
    let email = format!("{username}@localhost");
    let password_hash = auth::hash_password(password)?;
    user::insert(
        pool,
        &username,
        &email,
        &password_hash,
        &username,
        Role::Admin,
        Utc::now(),
    )
    .await?;
    Ok(true)
}
