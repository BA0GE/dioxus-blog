//! 文章领域模型与业务规则。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::taxonomy::TermDto;
use crate::error::AppError;

/// 文章标题长度上限。
pub const TITLE_MAX_LEN: usize = 100;
/// 文章摘要长度上限。
pub const SUMMARY_MAX_LEN: usize = 200;
/// 摘要缺省时从正文派生的字符数。
pub const SUMMARY_DERIVE_LEN: usize = 120;
/// 首页分页大小。
pub const PAGE_SIZE: i64 = 10;

/// 文章状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArticleStatus {
    /// 草稿：不公开。
    Draft,
    /// 已发布。
    Published,
}

impl ArticleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ArticleStatus::Draft => "draft",
            ArticleStatus::Published => "published",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(ArticleStatus::Draft),
            "published" => Some(ArticleStatus::Published),
            _ => None,
        }
    }

    pub fn is_published(self) -> bool {
        matches!(self, ArticleStatus::Published)
    }
}

/// 文章实体。
#[derive(Clone, Debug)]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub summary: String,
    pub content_md: String,
    pub cover_path: Option<String>,
    pub status: ArticleStatus,
    pub category_id: Option<i64>,
    pub author_id: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published_at: Option<DateTime<Utc>>,
}

/// 列表中的文章摘要。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArticleSummaryDto {
    pub id: i64,
    pub title: String,
    pub summary: String,
    pub cover_path: Option<String>,
    pub category: Option<TermDto>,
    pub tags: Vec<TermDto>,
    pub status: ArticleStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

/// 文章详情（含渲染后的安全 HTML）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArticleDetailDto {
    pub id: i64,
    pub title: String,
    pub summary: String,
    pub content_html: String,
    pub cover_path: Option<String>,
    pub category: Option<TermDto>,
    pub tags: Vec<TermDto>,
    pub author_name: String,
    pub author_username: String,
    pub status: ArticleStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
    /// 点赞数（公开详情填充）。
    pub like_count: i64,
    /// 当前用户是否已点赞（公开详情填充）。
    pub liked_by_me: bool,
    /// 评论数（公开详情填充）。
    pub comment_count: i64,
}

/// 管理后台编辑表单数据（原始 Markdown）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArticleEditDto {
    pub id: Option<i64>,
    pub title: String,
    pub summary: String,
    pub content_md: String,
    pub cover_path: Option<String>,
    pub category_id: Option<i64>,
    pub tag_names: Vec<String>,
    pub status: ArticleStatus,
}

/// 保存文章输入。
#[derive(Clone, Debug)]
pub struct SaveArticleInput {
    pub id: Option<i64>,
    pub title: String,
    pub summary: String,
    pub content_md: String,
    pub cover_path: Option<String>,
    pub category_id: Option<i64>,
    pub tag_names: Vec<String>,
    pub status: ArticleStatus,
    pub author_id: i64,
}

/// 点赞状态 DTO。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LikeStateDto {
    pub liked: bool,
    pub count: i64,
}

/// 管理后台保存文章表单（Server Function 参数）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveArticleForm {
    pub id: Option<i64>,
    pub title: String,
    pub summary: String,
    pub content_md: String,
    pub cover_path: Option<String>,
    pub category_id: Option<i64>,
    pub tag_names: Vec<String>,
    pub published: bool,
}

/// Markdown 导入结果摘要。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportResultDto {
    pub article_id: i64,
    pub title: String,
    pub tag_count: usize,
    pub category: Option<String>,
}

/// 文章列表（含分页信息）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArticlePageDto {
    pub items: Vec<ArticleSummaryDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

/// 首页/分类页/标签页数据。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ListingDataDto {
    pub articles: ArticlePageDto,
    pub categories: Vec<TermDto>,
    pub tags: Vec<TermDto>,
}

/// 管理后台编辑器数据。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EditorDataDto {
    pub article: Option<ArticleEditDto>,
    pub categories: Vec<TermDto>,
}

/// 管理后台统计。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdminStatsDto {
    pub articles_total: i64,
    pub articles_published: i64,
    pub categories: i64,
    pub tags: i64,
    pub users: i64,
    pub comments: i64,
    pub likes: i64,
}

/// 校验标题：1-100 个字符。
pub fn validate_title(raw: &str) -> Result<String, AppError> {
    let value = raw.trim();
    let len = value.chars().count();
    if len == 0 || len > TITLE_MAX_LEN {
        return Err(AppError::Validation(format!(
            "标题长度需要为 1-{TITLE_MAX_LEN} 个字符"
        )));
    }
    Ok(value.to_string())
}

/// 校验摘要：不超过 200 个字符。
pub fn validate_summary(raw: &str) -> Result<String, AppError> {
    let value = raw.trim();
    let len = value.chars().count();
    if len > SUMMARY_MAX_LEN {
        return Err(AppError::Validation(format!(
            "摘要不能超过 {SUMMARY_MAX_LEN} 个字符"
        )));
    }
    Ok(value.to_string())
}

/// 从正文派生摘要：跳过标题/代码块/引用/表格行，取前 120 个字符。
pub fn derive_summary(content_md: &str) -> String {
    let mut in_fence = false;
    let mut text: Vec<&str> = Vec::new();
    for line in content_md.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with('>')
            || trimmed.starts_with('|')
        {
            continue;
        }
        text.push(trimmed);
    }
    let joined = text.join(" ");
    let count = joined.chars().count();
    if count <= SUMMARY_DERIVE_LEN {
        joined
    } else {
        let truncated: String = joined.chars().take(SUMMARY_DERIVE_LEN).collect();
        format!("{truncated}…")
    }
}
