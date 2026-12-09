//! 认证基础设施：密码哈希、Session Token、Cookie 工具。

use std::time::Duration;

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use cookie::{Cookie, CookieBuilder, SameSite};
use dioxus_logger::tracing;
use uuid::Uuid;

use crate::error::AppError;

/// Session 有效期（30 天）。
pub const SESSION_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// 对密码做 Argon2id 哈希（自动随机盐），返回 PHC 字符串。
pub fn hash_password(password: &str) -> Result<String, AppError> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|e| {
            tracing::error!("argon2 hash failed: {e}");
            AppError::Internal
        })
}

/// 校验密码与存储的 PHC 哈希是否匹配。
pub fn verify_password(password: &str, phc: &str) -> bool {
    match PasswordHash::new(phc) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(e) => {
            tracing::warn!("invalid stored password hash: {e}");
            false
        }
    }
}

/// 生成新的 Session Token（122 位随机）。
pub fn new_session_token() -> String {
    Uuid::new_v4().simple().to_string()
}

/// 从 Cookie 请求头中解析指定名称的值。
pub fn parse_cookie(header_value: &str, name: &str) -> Option<String> {
    header_value
        .split(';')
        .filter_map(|pair| pair.trim().parse::<Cookie<'_>>().ok())
        .find(|cookie| cookie.name() == name)
        .map(|cookie| cookie.value().to_string())
}

/// 构建 Session Cookie 的 Set-Cookie 值。
///
/// HttpOnly + SameSite=Lax：JS 不可读，跨站 POST 不携带，兼顾基础 CSRF 防护。
pub fn session_cookie(name: &str, value: &str, max_age: Duration) -> String {
    CookieBuilder::new(name, value)
        .http_only(true)
        .path("/")
        .same_site(SameSite::Lax)
        .max_age(cookie::time::Duration::seconds(max_age.as_secs() as i64))
        .build()
        .to_string()
}

/// 构建用于删除 Cookie 的 Set-Cookie 值。
pub fn expired_cookie(name: &str) -> String {
    CookieBuilder::new(name, "")
        .http_only(true)
        .path("/")
        .same_site(SameSite::Lax)
        .max_age(cookie::time::Duration::seconds(0))
        .build()
        .to_string()
}
