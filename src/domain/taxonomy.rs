//! 分类与标签领域模型。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// 分类/标签名称长度上限。
pub const TERM_NAME_MAX_LEN: usize = 40;

/// 分类。
#[derive(Clone, Debug)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: DateTime<Utc>,
}

/// 标签。
#[derive(Clone, Debug)]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: DateTime<Utc>,
}

/// 分类/标签的轻量引用（用于文章列表与导航）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TermDto {
    pub id: i64,
    pub name: String,
    pub slug: String,
}

impl From<&Category> for TermDto {
    fn from(category: &Category) -> Self {
        Self {
            id: category.id,
            name: category.name.clone(),
            slug: category.slug.clone(),
        }
    }
}

impl From<&Tag> for TermDto {
    fn from(tag: &Tag) -> Self {
        Self {
            id: tag.id,
            name: tag.name.clone(),
            slug: tag.slug.clone(),
        }
    }
}

/// 校验分类/标签名称：1-40 个字符。
pub fn validate_term_name(raw: &str) -> Result<String, AppError> {
    let value = raw.trim();
    let len = value.chars().count();
    if len == 0 || len > TERM_NAME_MAX_LEN {
        return Err(AppError::Validation(format!(
            "名称长度需要为 1-{TERM_NAME_MAX_LEN} 个字符"
        )));
    }
    Ok(value.to_string())
}

/// 生成 URL slug：
///
/// - 保留字母/数字（含 Unicode），转小写。
/// - 其他字符转为 `-`，连续分隔符合并，首尾去除。
/// - 全部为分隔符时回退为原始名称。
pub fn generate_slug(name: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = true;
    for c in name.trim().chars() {
        if c.is_alphanumeric() {
            for lower in c.to_lowercase() {
                slug.push(lower);
            }
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        name.trim().to_string()
    } else {
        slug
    }
}
