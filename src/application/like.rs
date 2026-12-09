//! 点赞数据访问与用例。

use chrono::Utc;

use crate::domain::article::LikeStateDto;
use crate::domain::user::User;
use crate::error::AppError;
use crate::infrastructure::db;

/// 文章点赞数。
pub async fn count(pool: &db::Db, article_id: i64) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM likes WHERE article_id = $1")
        .bind(article_id)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// 全站点赞总数。
pub async fn count_all(pool: &db::Db) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM likes")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// 用户是否已点赞。
pub async fn liked_by(pool: &db::Db, article_id: i64, user_id: i64) -> Result<bool, AppError> {
    let row: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM likes WHERE article_id = $1 AND user_id = $2")
            .bind(article_id)
            .bind(user_id)
            .fetch_one(pool)
            .await?;
    Ok(row.0 > 0)
}

/// 切换点赞状态，返回切换后的状态。
///
/// 规则：文章必须存在且已发布；同一用户重复切换不重复计数。
pub async fn toggle(pool: &db::Db, article_id: i64, user: &User) -> Result<LikeStateDto, AppError> {
    let article: Option<(String,)> = sqlx::query_as("SELECT status FROM articles WHERE id = $1")
        .bind(article_id)
        .fetch_optional(pool)
        .await?;
    let Some((status,)) = article else {
        return Err(AppError::NotFound("文章".to_string()));
    };
    if !crate::domain::article::ArticleStatus::parse(&status)
        .map(|s| s.is_published())
        .unwrap_or(false)
    {
        return Err(AppError::Validation("只能点赞已发布的文章".to_string()));
    }

    let already = liked_by(pool, article_id, user.id).await?;
    if already {
        sqlx::query("DELETE FROM likes WHERE article_id = $1 AND user_id = $2")
            .bind(article_id)
            .bind(user.id)
            .execute(pool)
            .await?;
    } else {
        sqlx::query("INSERT INTO likes (article_id, user_id, created_at) VALUES ($1, $2, $3)")
            .bind(article_id)
            .bind(user.id)
            .bind(db::ts_encode(&Utc::now()))
            .execute(pool)
            .await?;
    }

    Ok(LikeStateDto {
        liked: !already,
        count: count(pool, article_id).await?,
    })
}
