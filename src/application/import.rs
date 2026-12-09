//! Markdown 文件导入。
//!
//! 解析 YAML Front Matter（title/summary/tags/category 等），
//! 未识别的元数据不会导致失败；导入结果默认为草稿，不覆盖已有文章。

use crate::application::article;
use crate::domain::article::{Article, ArticleStatus, ImportResultDto, SaveArticleInput};
use crate::error::AppError;
use crate::infrastructure::db;

/// 导入的文件大小上限（2 MB）。
pub const MAX_IMPORT_SIZE: usize = 2 * 1024 * 1024;

/// 解析后的导入结果。
#[derive(Clone, Debug)]
pub struct ImportedArticle {
    pub title: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub category: Option<String>,
    pub content_md: String,
}

/// 拆分 Front Matter 与正文。
///
/// 返回 `(front_matter, body)`；没有 Front Matter 时前者为空串。
fn split_front_matter(content: &str) -> (String, String) {
    let mut lines = content.lines();
    // 必须以独占一行的 --- 开始。
    if lines.next().map(str::trim) != Some("---") {
        return (String::new(), content.to_string());
    }
    let mut front = Vec::new();
    for line in lines.by_ref() {
        if line.trim() == "---" {
            let body: String = content
                .lines()
                .skip(front.len() + 2)
                .collect::<Vec<_>>()
                .join("\n");
            return (front.join("\n"), body);
        }
        front.push(line);
    }
    // 没有结束的 ---：整体视为正文。
    (String::new(), content.to_string())
}

/// 解析 Front Matter 的简单键值（支持逗号分隔与 `- item` 列表）。
fn parse_front_matter(
    front: &str,
) -> (Option<String>, Option<String>, Vec<String>, Option<String>) {
    let mut title: Option<String> = None;
    let mut summary: Option<String> = None;
    let mut tags: Vec<String> = Vec::new();
    let mut category: Option<String> = None;

    let mut current_list: Option<&str> = None;

    for line in front.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // 列表项：属于上一个列表键。
        if let Some(key) = current_list {
            if let Some(item) = trimmed.strip_prefix("- ").map(str::trim) {
                if !item.is_empty() {
                    match key {
                        "tags" | "tag" => tags.push(item.to_string()),
                        _ => {}
                    }
                }
                continue;
            }
            current_list = None;
        }

        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim().to_lowercase();
        let value = value.trim();

        match key.as_str() {
            "title" => {
                title = clean_scalar(value);
                current_list = None;
            }
            "summary" | "description" | "excerpt" => {
                summary = clean_scalar(value);
                current_list = None;
            }
            "tags" | "tag" => {
                current_list = None;
                if let Some(value) = clean_scalar(value) {
                    // 支持内联列表写法 `tags: [a, b]`。
                    let value = value.trim();
                    let value = value.strip_prefix('[').unwrap_or(value);
                    let value = value.strip_suffix(']').unwrap_or(value);
                    for tag in value.split([',', '，']) {
                        let tag = tag.trim();
                        if !tag.is_empty() {
                            tags.push(tag.to_string());
                        }
                    }
                } else {
                    // `tags:` 后接列表项。
                    current_list = Some("tags");
                }
            }
            "category" | "categories" => {
                category = clean_scalar(value);
                current_list = None;
            }
            // 其余键（date 等）忽略。
            _ => {
                current_list = None;
            }
        }
    }

    (title, summary, tags, category)
}

/// 清理标量值：去引号。
fn clean_scalar(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let unquoted = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')));
    Some(unquoted.unwrap_or(value).to_string())
}

/// 从正文提取第一个 `# 标题` 作为标题回退。
fn heading_title(body: &str) -> Option<String> {
    body.lines()
        .map(str::trim)
        .find(|line| line.starts_with("# "))
        .map(|line| line.trim_start_matches('#').trim().to_string())
        .filter(|t| !t.is_empty())
}

/// 解析 Markdown 文件内容为导入结果。
///
/// 标题优先级：Front Matter > 正文一级标题 > 文件名。
pub fn parse_markdown_file(filename: &str, content: &str) -> Result<ImportedArticle, AppError> {
    if content.trim().is_empty() {
        return Err(AppError::Validation("文件内容为空".to_string()));
    }
    if content.len() > MAX_IMPORT_SIZE {
        return Err(AppError::Validation(format!(
            "文件过大（上限 {} KB）",
            MAX_IMPORT_SIZE / 1024
        )));
    }

    let (front, body) = split_front_matter(content);
    let (fm_title, fm_summary, fm_tags, fm_category) = parse_front_matter(&front);

    let stem = filename
        .rsplit_once('/')
        .map(|(_, name)| name)
        .unwrap_or(filename)
        .trim_end_matches(".md")
        .trim_end_matches(".markdown");

    let title = fm_title
        .or_else(|| heading_title(&body))
        .or_else(|| {
            let stem = stem.trim();
            if stem.is_empty() {
                None
            } else {
                Some(stem.to_string())
            }
        })
        .ok_or_else(|| AppError::Validation("无法确定文章标题".to_string()))?;

    Ok(ImportedArticle {
        title,
        summary: fm_summary.unwrap_or_default(),
        tags: fm_tags,
        category: fm_category,
        content_md: body.trim().to_string(),
    })
}

/// 解析并导入为草稿文章。
pub async fn import_article(
    pool: &db::Db,
    author_id: i64,
    filename: &str,
    content: &str,
) -> Result<ImportResultDto, AppError> {
    let imported = parse_markdown_file(filename, content)?;

    // 分类按名称精确匹配；不存在则忽略（不自动创建分类）。
    let category_id = match &imported.category {
        Some(name) => {
            let row: Option<(i64,)> = sqlx::query_as("SELECT id FROM categories WHERE name = $1")
                .bind(name.trim())
                .fetch_optional(pool)
                .await?;
            row.map(|(id,)| id)
        }
        None => None,
    };

    let saved: Article = article::save_article(
        pool,
        &SaveArticleInput {
            id: None,
            title: imported.title.clone(),
            summary: imported.summary,
            content_md: imported.content_md,
            cover_path: None,
            category_id,
            tag_names: imported.tags.clone(),
            publish_at: None,
            status: ArticleStatus::Draft,
            author_id,
        },
    )
    .await?;

    Ok(ImportResultDto {
        article_id: saved.id,
        title: saved.title,
        tag_count: {
            // 统计该文章实际关联的标签数。
            let row: (i64,) =
                sqlx::query_as("SELECT COUNT(*) FROM article_tags WHERE article_id = $1")
                    .bind(saved.id)
                    .fetch_one(pool)
                    .await?;
            row.0 as usize
        },
        category: imported.category,
    })
}
