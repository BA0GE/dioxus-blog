//! 评论领域模型与业务规则。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// 评论内容长度上限。
pub const COMMENT_MAX_LEN: usize = 1000;

/// 评论实体。
#[derive(Clone, Debug)]
pub struct Comment {
    pub id: i64,
    pub article_id: i64,
    pub user_id: i64,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

/// 评论 DTO（含作者信息与删除权限标记）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommentDto {
    pub id: i64,
    pub article_id: i64,
    pub author_name: String,
    pub author_username: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    /// 当前访问者是否可删除该评论（本人或管理员）。
    pub can_delete: bool,
}

/// 校验评论内容：1-1000 个字符。
pub fn validate_content(raw: &str) -> Result<String, AppError> {
    let value = raw.trim();
    let len = value.chars().count();
    if len == 0 || len > COMMENT_MAX_LEN {
        return Err(AppError::Validation(format!(
            "评论内容长度需要为 1-{COMMENT_MAX_LEN} 个字符"
        )));
    }
    Ok(value.to_string())
}

/// 管理后台评论 DTO（含所属文章标题）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdminCommentDto {
    pub id: i64,
    pub article_id: i64,
    pub article_title: String,
    pub author_name: String,
    pub author_username: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

/// 管理后台评论分页数据。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommentAdminPageDto {
    pub items: Vec<AdminCommentDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}
