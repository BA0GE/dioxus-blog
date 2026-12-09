//! 评论数据访问与用例。

use chrono::{DateTime, Utc};
use sqlx::FromRow;

use crate::domain::comment::{validate_content, Comment, CommentDto};
use crate::domain::user::User;
use crate::error::AppError;
use crate::infrastructure::db;

#[derive(Clone, Debug, FromRow)]
struct CommentRow {
    id: i64,
    article_id: i64,
    user_id: i64,
    content: String,
    created_at: DateTime<Utc>,
}

impl From<CommentRow> for Comment {
    fn from(row: CommentRow) -> Self {
        Self {
            id: row.id,
            article_id: row.article_id,
            user_id: row.user_id,
            content: row.content,
            created_at: row.created_at,
        }
    }
}

#[derive(Clone, Debug, FromRow)]
struct CommentWithAuthorRow {
    id: i64,
    article_id: i64,
    user_id: i64,
    content: String,
    created_at: DateTime<Utc>,
    author_name: String,
    author_username: String,
}

/// 文章评论列表（按时间正序）。
pub async fn list_for_article(
    pool: &db::Db,
    article_id: i64,
    viewer: Option<&User>,
) -> Result<Vec<CommentDto>, AppError> {
    let rows = sqlx::query_as::<_, CommentWithAuthorRow>(
        "SELECT c.id, c.article_id, c.user_id, c.content, c.created_at,
                u.display_name AS author_name, u.username AS author_username
         FROM comments c
         JOIN users u ON c.user_id = u.id
         WHERE c.article_id = ?
         ORDER BY c.created_at ASC, c.id ASC",
    )
    .bind(article_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let can_delete = viewer.map(|v| v.id == row.user_id || v.is_admin()) == Some(true);
            CommentDto {
                id: row.id,
                article_id: row.article_id,
                author_name: row.author_name,
                author_username: row.author_username,
                content: row.content,
                created_at: row.created_at,
                can_delete,
            }
        })
        .collect())
}

/// 发表评论（文章必须存在）。
pub async fn add(
    pool: &db::Db,
    article_id: i64,
    user: &User,
    content: &str,
) -> Result<CommentDto, AppError> {
    let content = validate_content(content)?;

    let article_exists: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM articles WHERE id = ?")
        .bind(article_id)
        .fetch_one(pool)
        .await?;
    if article_exists.0 == 0 {
        return Err(AppError::NotFound("文章".to_string()));
    }

    let now = Utc::now();
    let row: CommentRow = sqlx::query_as(
        "INSERT INTO comments (article_id, user_id, content, created_at)
         VALUES (?, ?, ?, ?)
         RETURNING id, article_id, user_id, content, created_at",
    )
    .bind(article_id)
    .bind(user.id)
    .bind(&content)
    .bind(now)
    .fetch_one(pool)
    .await?;

    let comment: Comment = row.into();
    Ok(CommentDto {
        id: comment.id,
        article_id: comment.article_id,
        author_name: user.display_name.clone(),
        author_username: user.username.clone(),
        content: comment.content,
        created_at: comment.created_at,
        can_delete: true,
    })
}

/// 删除评论：本人或管理员。
pub async fn delete(pool: &db::Db, comment_id: i64, viewer: &User) -> Result<(), AppError> {
    let row = sqlx::query_as::<_, CommentRow>(
        "SELECT id, article_id, user_id, content, created_at FROM comments WHERE id = ?",
    )
    .bind(comment_id)
    .fetch_optional(pool)
    .await?;

    let comment: Comment = row
        .map(|row: CommentRow| Comment::from(row))
        .ok_or(AppError::NotFound("评论".to_string()))?;

    if comment.user_id != viewer.id && !viewer.is_admin() {
        return Err(AppError::Forbidden);
    }

    sqlx::query("DELETE FROM comments WHERE id = ?")
        .bind(comment_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// 文章评论数。
pub async fn count(pool: &db::Db, article_id: i64) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM comments WHERE article_id = ?")
        .bind(article_id)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// 全站评论总数。
pub async fn count_all(pool: &db::Db) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM comments")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}
