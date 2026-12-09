//! 评论数据访问与用例。

use chrono::Utc;
use sqlx::FromRow;

use crate::domain::comment::{
    validate_content, AdminCommentDto, Comment, CommentAdminPageDto, CommentDto,
};
use crate::domain::user::User;
use crate::error::AppError;
use crate::infrastructure::db;

#[derive(Clone, Debug, FromRow)]
struct CommentRow {
    id: i64,
    article_id: i64,
    user_id: i64,
    content: String,
    created_at: String,
}

fn comment_from_row(row: CommentRow) -> Result<Comment, AppError> {
    Ok(Comment {
        id: row.id,
        article_id: row.article_id,
        user_id: row.user_id,
        content: row.content,
        created_at: db::ts_decode(&row.created_at)?,
    })
}

#[derive(Clone, Debug, FromRow)]
struct CommentWithAuthorRow {
    id: i64,
    article_id: i64,
    user_id: i64,
    content: String,
    created_at: String,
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
         WHERE c.article_id = $1
         ORDER BY c.created_at ASC, c.id ASC",
    )
    .bind(article_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| -> Result<CommentDto, AppError> {
            let can_delete = viewer.map(|v| v.id == row.user_id || v.is_admin()) == Some(true);
            Ok(CommentDto {
                id: row.id,
                article_id: row.article_id,
                author_name: row.author_name,
                author_username: row.author_username,
                content: row.content,
                created_at: db::ts_decode(&row.created_at)?,
                can_delete,
            })
        })
        .collect()
}

/// 发表评论（文章必须存在）。
pub async fn add(
    pool: &db::Db,
    article_id: i64,
    user: &User,
    content: &str,
) -> Result<CommentDto, AppError> {
    let content = validate_content(content)?;

    let article_exists: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM articles WHERE id = $1")
        .bind(article_id)
        .fetch_one(pool)
        .await?;
    if article_exists.0 == 0 {
        return Err(AppError::NotFound("文章".to_string()));
    }

    let now = Utc::now();
    let row: CommentRow = sqlx::query_as(
        "INSERT INTO comments (article_id, user_id, content, created_at)
         VALUES ($1, $2, $3, $4)
         RETURNING id, article_id, user_id, content, created_at",
    )
    .bind(article_id)
    .bind(user.id)
    .bind(&content)
    .bind(db::ts_encode(&now))
    .fetch_one(pool)
    .await?;

    let comment = comment_from_row(row)?;
    let dto = CommentDto {
        id: comment.id,
        article_id: comment.article_id,
        author_name: user.display_name.clone(),
        author_username: user.username.clone(),
        content: comment.content,
        created_at: comment.created_at,
        can_delete: true,
    };

    // 邮件通知文章作者（SMTP 未配置时静默跳过；失败只记日志）。
    let author_row: Option<(String, String, String, i64)> = sqlx::query_as(
        "SELECT u.email, u.display_name, a.title, a.author_id
         FROM articles a
         JOIN users u ON a.author_id = u.id
         WHERE a.id = $1",
    )
    .bind(article_id)
    .fetch_optional(pool)
    .await?;
    if let Some((author_email, author_name, article_title, author_id)) = author_row {
        if author_id != user.id {
            let subject = format!("《{article_title}》有新评论");
            let body = format!(
                "{author_name}，{} 评论了你的文章《{article_title}》：\n\n{}\n",
                user.display_name, content
            );
            tokio::spawn(async move {
                if let Err(err) =
                    crate::infrastructure::mailer::send(&author_email, &subject, &body).await
                {
                    dioxus_logger::tracing::warn!("comment mail failed: {err}");
                }
            });
        }
    }

    Ok(dto)
}

/// 删除评论：本人或管理员。
pub async fn delete(pool: &db::Db, comment_id: i64, viewer: &User) -> Result<(), AppError> {
    let row = sqlx::query_as::<_, CommentRow>(
        "SELECT id, article_id, user_id, content, created_at FROM comments WHERE id = $1",
    )
    .bind(comment_id)
    .fetch_optional(pool)
    .await?;

    let comment: Comment = row
        .map(comment_from_row)
        .transpose()?
        .ok_or(AppError::NotFound("评论".to_string()))?;

    if comment.user_id != viewer.id && !viewer.is_admin() {
        return Err(AppError::Forbidden);
    }

    sqlx::query("DELETE FROM comments WHERE id = $1")
        .bind(comment_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// 文章评论数。
pub async fn count(pool: &db::Db, article_id: i64) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM comments WHERE article_id = $1")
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

/// 管理后台分页大小。
const PAGE_SIZE: i64 = 10;

#[derive(Clone, Debug, FromRow)]
struct AdminCommentRow {
    id: i64,
    article_id: i64,
    article_title: String,
    author_name: String,
    author_username: String,
    content: String,
    created_at: String,
}

/// 管理后台评论列表（按时间倒序，分页）。
pub async fn admin_list(pool: &db::Db, page: u32) -> Result<CommentAdminPageDto, AppError> {
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM comments")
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

    let rows = sqlx::query_as::<_, AdminCommentRow>(
        "SELECT c.id, c.article_id, a.title AS article_title,
                u.display_name AS author_name, u.username AS author_username,
                c.content, c.created_at
         FROM comments c
         JOIN articles a ON c.article_id = a.id
         JOIN users u ON c.user_id = u.id
         ORDER BY c.created_at DESC, c.id DESC
         LIMIT $1 OFFSET $2",
    )
    .bind(PAGE_SIZE)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(CommentAdminPageDto {
        items: rows
            .into_iter()
            .map(|row| -> Result<AdminCommentDto, AppError> {
                Ok(AdminCommentDto {
                    id: row.id,
                    article_id: row.article_id,
                    article_title: row.article_title,
                    author_name: row.author_name,
                    author_username: row.author_username,
                    content: row.content,
                    created_at: db::ts_decode(&row.created_at)?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?,
        total: total.0,
        page,
        page_size,
        total_pages,
    })
}
