//! 用户领域模型与业务规则。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

// ---------- 校验规则常量 ----------

pub const USERNAME_MIN_LEN: usize = 3;
pub const USERNAME_MAX_LEN: usize = 20;
pub const EMAIL_MAX_LEN: usize = 254;
pub const PASSWORD_MIN_LEN: usize = 8;
pub const PASSWORD_MAX_LEN: usize = 72;
pub const DISPLAY_NAME_MAX_LEN: usize = 50;
pub const BIO_MAX_LEN: usize = 280;

// ---------- 角色 ----------

/// 用户角色。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// 管理员。
    Admin,
    /// 普通用户。
    User,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::User => "user",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "admin" => Some(Role::Admin),
            "user" => Some(Role::User),
            _ => None,
        }
    }

    pub fn is_admin(self) -> bool {
        matches!(self, Role::Admin)
    }
}

// ---------- 实体 ----------

/// 用户实体（含密码哈希，仅在服务端流转）。
#[derive(Clone, Debug)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_path: Option<String>,
    pub role: Role,
    pub created_at: DateTime<Utc>,
    /// GitHub OAuth 身份 ID。
    pub github_id: Option<String>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role.is_admin()
    }
}

/// 公开用户信息（不含邮箱，用于个人主页等公开场景）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_path: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<&User> for UserPublic {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            username: user.username.clone(),
            display_name: user.display_name.clone(),
            bio: user.bio.clone(),
            avatar_path: user.avatar_path.clone(),
            created_at: user.created_at,
        }
    }
}

/// 当前登录用户信息（含邮箱，用于本人和管理员）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_path: Option<String>,
    pub role: Role,
    pub created_at: DateTime<Utc>,
}

impl From<&User> for UserDto {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            username: user.username.clone(),
            email: user.email.clone(),
            display_name: user.display_name.clone(),
            bio: user.bio.clone(),
            avatar_path: user.avatar_path.clone(),
            role: user.role,
            created_at: user.created_at,
        }
    }
}

/// 管理后台用户分页数据。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserAdminPageDto {
    pub items: Vec<UserDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

// ---------- 校验 ----------

/// 用户名：3-20 位字母、数字、下划线、连字符。
pub fn validate_username(raw: &str) -> Result<String, AppError> {
    let value = raw.trim();
    let len = value.chars().count();
    if !(USERNAME_MIN_LEN..=USERNAME_MAX_LEN).contains(&len) {
        return Err(AppError::Validation(format!(
            "用户名长度需要为 {USERNAME_MIN_LEN}-{USERNAME_MAX_LEN} 个字符"
        )));
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(AppError::Validation(
            "用户名只能包含字母、数字、下划线和连字符".to_string(),
        ));
    }
    Ok(value.to_string())
}

/// 邮箱：基础格式校验，统一转小写。
pub fn validate_email(raw: &str) -> Result<String, AppError> {
    let value = raw.trim().to_lowercase();
    let len = value.chars().count();
    if len == 0 || len > EMAIL_MAX_LEN {
        return Err(AppError::Validation("邮箱格式不正确".to_string()));
    }
    let (local, domain) = value
        .split_once('@')
        .filter(|(_, d)| !d.is_empty())
        .ok_or(AppError::Validation("邮箱格式不正确".to_string()))?;
    if local.is_empty() || !domain.contains('.') {
        return Err(AppError::Validation("邮箱格式不正确".to_string()));
    }
    if value.chars().any(char::is_whitespace) {
        return Err(AppError::Validation("邮箱格式不正确".to_string()));
    }
    Ok(value)
}

/// 密码：8-72 位。
pub fn validate_password(raw: &str) -> Result<String, AppError> {
    let len = raw.chars().count();
    if !(PASSWORD_MIN_LEN..=PASSWORD_MAX_LEN).contains(&len) {
        return Err(AppError::Validation(format!(
            "密码长度需要为 {PASSWORD_MIN_LEN}-{PASSWORD_MAX_LEN} 个字符"
        )));
    }
    Ok(raw.to_string())
}

/// 昵称：1-50 位。
pub fn validate_display_name(raw: &str) -> Result<String, AppError> {
    let value = raw.trim();
    let len = value.chars().count();
    if len == 0 || len > DISPLAY_NAME_MAX_LEN {
        return Err(AppError::Validation(format!(
            "昵称长度需要为 1-{DISPLAY_NAME_MAX_LEN} 个字符"
        )));
    }
    Ok(value.to_string())
}

/// 个人简介：不超过 280 位。
pub fn validate_bio(raw: &str) -> Result<String, AppError> {
    let value = raw.trim();
    let len = value.chars().count();
    if len > BIO_MAX_LEN {
        return Err(AppError::Validation(format!(
            "简介不能超过 {BIO_MAX_LEN} 个字符"
        )));
    }
    Ok(value.to_string())
}
