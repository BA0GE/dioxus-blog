//! 分类与标签数据访问。

use chrono::Utc;
use sqlx::FromRow;

use crate::domain::taxonomy::{generate_slug, validate_term_name, Category, Tag};
use crate::error::AppError;
use crate::infrastructure::db::{self, Db};

#[derive(Clone, Debug, FromRow)]
struct CategoryRow {
    id: i64,
    name: String,
    slug: String,
    created_at: String,
}

fn category_from_row(row: CategoryRow) -> Result<Category, AppError> {
    Ok(Category {
        id: row.id,
        name: row.name,
        slug: row.slug,
        created_at: db::ts_decode(&row.created_at)?,
    })
}

#[derive(Clone, Debug, FromRow)]
struct TagRow {
    id: i64,
    name: String,
    slug: String,
    created_at: String,
}

fn tag_from_row(row: TagRow) -> Result<Tag, AppError> {
    Ok(Tag {
        id: row.id,
        name: row.name,
        slug: row.slug,
        created_at: db::ts_decode(&row.created_at)?,
    })
}

/// 所有分类（按名称排序）。
pub async fn list_categories(pool: &Db) -> Result<Vec<Category>, AppError> {
    let rows = sqlx::query_as::<_, CategoryRow>(
        "SELECT id, name, slug, created_at FROM categories ORDER BY name",
    )
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(category_from_row).collect()
}

/// 所有标签（按名称排序）。
pub async fn list_tags(pool: &Db) -> Result<Vec<Tag>, AppError> {
    let rows =
        sqlx::query_as::<_, TagRow>("SELECT id, name, slug, created_at FROM tags ORDER BY name")
            .fetch_all(pool)
            .await?;
    rows.into_iter().map(tag_from_row).collect()
}

/// 按 slug 查询分类。
pub async fn find_category_by_slug(pool: &Db, slug: &str) -> Result<Option<Category>, AppError> {
    let row = sqlx::query_as::<_, CategoryRow>(
        "SELECT id, name, slug, created_at FROM categories WHERE slug = $1",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;
    row.map(category_from_row).transpose()
}

/// 按 slug 查询标签。
pub async fn find_tag_by_slug(pool: &Db, slug: &str) -> Result<Option<Tag>, AppError> {
    let row =
        sqlx::query_as::<_, TagRow>("SELECT id, name, slug, created_at FROM tags WHERE slug = $1")
            .bind(slug)
            .fetch_optional(pool)
            .await?;
    row.map(tag_from_row).transpose()
}

async fn find_category_by_name(pool: &Db, name: &str) -> Result<Option<Category>, AppError> {
    let row = sqlx::query_as::<_, CategoryRow>(
        "SELECT id, name, slug, created_at FROM categories WHERE name = $1",
    )
    .bind(name)
    .fetch_optional(pool)
    .await?;
    row.map(category_from_row).transpose()
}

async fn find_tag_by_name(pool: &Db, name: &str) -> Result<Option<Tag>, AppError> {
    let row =
        sqlx::query_as::<_, TagRow>("SELECT id, name, slug, created_at FROM tags WHERE name = $1")
            .bind(name)
            .fetch_optional(pool)
            .await?;
    row.map(tag_from_row).transpose()
}

/// 检查 slug 是否已被占用。
async fn slug_taken(pool: &Db, categories: bool, slug: &str) -> Result<bool, AppError> {
    let count: (i64,) = if categories {
        sqlx::query_as("SELECT COUNT(*) FROM categories WHERE slug = $1")
            .bind(slug)
            .fetch_one(pool)
            .await?
    } else {
        sqlx::query_as("SELECT COUNT(*) FROM tags WHERE slug = $1")
            .bind(slug)
            .fetch_one(pool)
            .await?
    };
    Ok(count.0 > 0)
}

/// 在基础 slug 后追加序号直到唯一。
async fn unique_slug(pool: &Db, categories: bool, base: &str) -> Result<String, AppError> {
    let mut candidate = base.to_string();
    let mut suffix = 2;
    while slug_taken(pool, categories, &candidate).await? {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    Ok(candidate)
}

/// 创建分类（名称重复报 Conflict，slug 自动唯一化）。
pub async fn create_category(pool: &Db, name: &str) -> Result<Category, AppError> {
    let name = validate_term_name(name)?;
    if find_category_by_name(pool, &name).await?.is_some() {
        return Err(AppError::Conflict("分类已存在".to_string()));
    }
    let slug = unique_slug(pool, true, &generate_slug(&name)).await?;
    sqlx::query("INSERT INTO categories (name, slug, created_at) VALUES ($1, $2, $3)")
        .bind(&name)
        .bind(&slug)
        .bind(db::ts_encode(&Utc::now()))
        .execute(pool)
        .await?;
    find_category_by_name(pool, &name)
        .await?
        .ok_or(AppError::Internal)
}

/// 创建标签。
pub async fn create_tag(pool: &Db, name: &str) -> Result<Tag, AppError> {
    let name = validate_term_name(name)?;
    if find_tag_by_name(pool, &name).await?.is_some() {
        return Err(AppError::Conflict("标签已存在".to_string()));
    }
    let slug = unique_slug(pool, false, &generate_slug(&name)).await?;
    sqlx::query("INSERT INTO tags (name, slug, created_at) VALUES ($1, $2, $3)")
        .bind(&name)
        .bind(&slug)
        .bind(db::ts_encode(&Utc::now()))
        .execute(pool)
        .await?;
    find_tag_by_name(pool, &name)
        .await?
        .ok_or(AppError::Internal)
}

/// 删除分类（文章的分类引用置空）。
pub async fn delete_category(pool: &Db, id: i64) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("分类".to_string()));
    }
    Ok(())
}

/// 删除标签（同时解除与文章的关联）。
pub async fn delete_tag(pool: &Db, id: i64) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM tags WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("标签".to_string()));
    }
    Ok(())
}

/// 解析标签名列表：已存在则复用，不存在则创建；跳过空名与重复名。
pub async fn resolve_tags(pool: &Db, names: &[String]) -> Result<Vec<Tag>, AppError> {
    let mut tags: Vec<Tag> = Vec::new();
    for name in names {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        if tags.iter().any(|tag: &Tag| tag.name == name) {
            continue;
        }
        let tag = match find_tag_by_name(pool, name).await? {
            Some(tag) => tag,
            None => create_tag(pool, name).await?,
        };
        tags.push(tag);
    }
    Ok(tags)
}

/// 分类数量。
pub async fn count_categories(pool: &Db) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM categories")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// 标签数量。
pub async fn count_tags(pool: &Db) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tags")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}
