//! 文章数据访问与用例。

use chrono::{DateTime, Utc};
use sqlx::FromRow;
use sqlx::QueryBuilder;

use crate::application::taxonomy;
use crate::domain::article::{
    derive_summary, validate_summary, validate_title, Article, ArticleDetailDto, ArticleEditDto,
    ArticlePageDto, ArticleStatus, ArticleSummaryDto, SaveArticleInput, PAGE_SIZE,
};
use crate::domain::taxonomy::TermDto;
use crate::error::AppError;
use crate::infrastructure::{db, markdown};

/// 单篇文章标签数量上限。
pub const MAX_TAGS_PER_ARTICLE: usize = 10;

#[derive(Clone, Debug, FromRow)]
struct ArticleRow {
    id: i64,
    title: String,
    summary: String,
    content_md: String,
    cover_path: Option<String>,
    status: String,
    category_id: Option<i64>,
    author_id: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    published_at: Option<DateTime<Utc>>,
}

impl ArticleRow {
    fn into_article(self) -> Result<Article, AppError> {
        let status = ArticleStatus::parse(&self.status).ok_or(AppError::Internal)?;
        Ok(Article {
            id: self.id,
            title: self.title,
            summary: self.summary,
            content_md: self.content_md,
            cover_path: self.cover_path,
            status,
            category_id: self.category_id,
            author_id: self.author_id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            published_at: self.published_at,
        })
    }
}

#[derive(Clone, Debug, FromRow)]
struct ArticleListItemRow {
    id: i64,
    title: String,
    summary: String,
    cover_path: Option<String>,
    status: String,
    published_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
    category_id: Option<i64>,
    category_name: Option<String>,
    category_slug: Option<String>,
}

#[derive(Clone, Debug, FromRow)]
struct TagNameRow {
    id: i64,
    name: String,
    slug: String,
}

impl From<TagNameRow> for TermDto {
    fn from(row: TagNameRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            slug: row.slug,
        }
    }
}

#[derive(Clone, Debug, FromRow)]
struct DetailRow {
    id: i64,
    title: String,
    summary: String,
    content_md: String,
    cover_path: Option<String>,
    view_count: i64,
    status: String,
    category_id: Option<i64>,
    updated_at: DateTime<Utc>,
    published_at: Option<DateTime<Utc>>,
    author_name: String,
    author_username: String,
    category_name: Option<String>,
    category_slug: Option<String>,
}

/// 查询文章的标签。
async fn tags_of_article(pool: &db::Db, article_id: i64) -> Result<Vec<TermDto>, AppError> {
    let rows = sqlx::query_as::<_, TagNameRow>(
        "SELECT t.id, t.name, t.slug
         FROM tags t
         JOIN article_tags at ON at.tag_id = t.id
         WHERE at.article_id = ?
         ORDER BY t.name",
    )
    .bind(article_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(TermDto::from).collect())
}

fn build_summary_dto(
    row: ArticleListItemRow,
    tags: Vec<TermDto>,
) -> Result<ArticleSummaryDto, AppError> {
    let category = match (row.category_id, row.category_name, row.category_slug) {
        (Some(id), Some(name), Some(slug)) => Some(TermDto { id, name, slug }),
        _ => None,
    };
    let status = ArticleStatus::parse(&row.status).ok_or(AppError::Internal)?;
    Ok(ArticleSummaryDto {
        id: row.id,
        title: row.title,
        summary: row.summary,
        cover_path: row.cover_path,
        category,
        tags,
        status,
        published_at: row.published_at,
        updated_at: row.updated_at,
    })
}

/// 已发布文章列表（分页，可按分类/标签过滤，发布时间倒序）。
pub async fn list_published(
    pool: &db::Db,
    page: u32,
    category_slug: Option<&str>,
    tag_slug: Option<&str>,
) -> Result<ArticlePageDto, AppError> {
    // 先取总数，用于钳制页码。
    let total = count_published(pool, category_slug, tag_slug).await?;
    let page_size = PAGE_SIZE.max(1) as u32;
    let total_pages = if total == 0 {
        0
    } else {
        ((total + PAGE_SIZE - 1) / PAGE_SIZE) as u32
    };
    let page = page.clamp(1, total_pages.max(1));
    let offset = ((page - 1) as i64) * PAGE_SIZE;

    let mut qb = QueryBuilder::new(
        "SELECT a.id, a.title, a.summary, a.cover_path, a.status, a.published_at, a.updated_at,
                a.category_id, c.name AS category_name, c.slug AS category_slug
         FROM articles a
         LEFT JOIN categories c ON a.category_id = c.id
         WHERE a.status = 'published'",
    );
    if let Some(slug) = category_slug {
        qb.push(" AND c.slug = ");
        qb.push_bind(slug);
    }
    if let Some(tag_slug) = tag_slug {
        qb.push(
            " AND EXISTS (SELECT 1 FROM article_tags x JOIN tags t ON t.id = x.tag_id
                          WHERE x.article_id = a.id AND t.slug = ",
        );
        qb.push_bind(tag_slug);
        qb.push(")");
    }
    qb.push(" ORDER BY a.published_at DESC LIMIT ");
    qb.push_bind(PAGE_SIZE);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let rows = qb
        .build_query_as::<ArticleListItemRow>()
        .fetch_all(pool)
        .await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let tags = tags_of_article(pool, row.id).await?;
        items.push(build_summary_dto(row, tags)?);
    }

    Ok(ArticlePageDto {
        items,
        total,
        page,
        page_size,
        total_pages,
    })
}

async fn count_published(
    pool: &db::Db,
    category_slug: Option<&str>,
    tag_slug: Option<&str>,
) -> Result<i64, AppError> {
    let mut qb = QueryBuilder::new(
        "SELECT COUNT(*)
         FROM articles a
         LEFT JOIN categories c ON a.category_id = c.id
         WHERE a.status = 'published'",
    );
    if let Some(slug) = category_slug {
        qb.push(" AND c.slug = ");
        qb.push_bind(slug);
    }
    if let Some(tag_slug) = tag_slug {
        qb.push(
            " AND EXISTS (SELECT 1 FROM article_tags x JOIN tags t ON t.id = x.tag_id
                          WHERE x.article_id = a.id AND t.slug = ",
        );
        qb.push_bind(tag_slug);
        qb.push(")");
    }
    let row: (i64,) = qb.build_query_as().fetch_one(pool).await?;
    Ok(row.0)
}

/// 文章详情（含渲染后的 HTML 与作者信息）。
pub async fn get_detail(pool: &db::Db, id: i64) -> Result<Option<ArticleDetailDto>, AppError> {
    let row = sqlx::query_as::<_, DetailRow>(
        "SELECT a.id, a.title, a.summary, a.content_md, a.cover_path, a.view_count, a.status,
                a.category_id, a.updated_at, a.published_at,
                u.display_name AS author_name, u.username AS author_username,
                c.name AS category_name, c.slug AS category_slug
         FROM articles a
         JOIN users u ON a.author_id = u.id
         LEFT JOIN categories c ON a.category_id = c.id
         WHERE a.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    let category = match (row.category_id, row.category_name, row.category_slug) {
        (Some(id), Some(name), Some(slug)) => Some(TermDto { id, name, slug }),
        _ => None,
    };
    let tags = tags_of_article(pool, row.id).await?;
    let status = ArticleStatus::parse(&row.status).ok_or(AppError::Internal)?;
    let content_html = markdown::render_markdown(&row.content_md);

    Ok(Some(ArticleDetailDto {
        id: row.id,
        title: row.title,
        summary: row.summary,
        content_html,
        cover_path: row.cover_path,
        category,
        tags,
        author_name: row.author_name,
        author_username: row.author_username,
        status,
        published_at: row.published_at,
        updated_at: row.updated_at,
        like_count: 0,
        liked_by_me: false,
        comment_count: 0,
        view_count: row.view_count,
    }))
}

/// 管理后台：文章列表（可按状态过滤）。
pub async fn admin_list(
    pool: &db::Db,
    status: Option<ArticleStatus>,
    page: u32,
) -> Result<ArticlePageDto, AppError> {
    let total = {
        let mut qb = QueryBuilder::new("SELECT COUNT(*) FROM articles a");
        if let Some(status) = status {
            qb.push(" WHERE a.status = ");
            qb.push_bind(status.as_str());
        }
        let row: (i64,) = qb.build_query_as().fetch_one(pool).await?;
        row.0
    };

    let page_size = PAGE_SIZE.max(1) as u32;
    let total_pages = if total == 0 {
        0
    } else {
        ((total + PAGE_SIZE - 1) / PAGE_SIZE) as u32
    };
    let page = page.clamp(1, total_pages.max(1));
    let offset = ((page - 1) as i64) * PAGE_SIZE;

    let mut qb = QueryBuilder::new(
        "SELECT a.id, a.title, a.summary, a.cover_path, a.status, a.published_at, a.updated_at,
                a.category_id, c.name AS category_name, c.slug AS category_slug
         FROM articles a
         LEFT JOIN categories c ON a.category_id = c.id",
    );
    if let Some(status) = status {
        qb.push(" WHERE a.status = ");
        qb.push_bind(status.as_str());
    }
    qb.push(" ORDER BY a.updated_at DESC LIMIT ");
    qb.push_bind(PAGE_SIZE);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let rows = qb
        .build_query_as::<ArticleListItemRow>()
        .fetch_all(pool)
        .await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let tags = tags_of_article(pool, row.id).await?;
        items.push(build_summary_dto(row, tags)?);
    }

    Ok(ArticlePageDto {
        items,
        total,
        page,
        page_size,
        total_pages,
    })
}

/// 管理后台：读取文章用于编辑（原始 Markdown + 标签名）。
pub async fn get_for_edit(pool: &db::Db, id: i64) -> Result<Option<ArticleEditDto>, AppError> {
    let article = sqlx::query_as::<_, ArticleRow>(
        "SELECT id, title, summary, content_md, cover_path, status, category_id,
                author_id, created_at, updated_at, published_at
         FROM articles WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    let Some(article) = article else {
        return Ok(None);
    };
    let article = article.into_article()?;

    let tag_rows = sqlx::query_as::<_, TagNameRow>(
        "SELECT t.id, t.name, t.slug
         FROM tags t
         JOIN article_tags at ON at.tag_id = t.id
         WHERE at.article_id = ?
         ORDER BY t.name",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;

    Ok(Some(ArticleEditDto {
        id: Some(article.id),
        title: article.title,
        summary: article.summary,
        content_md: article.content_md,
        cover_path: article.cover_path,
        category_id: article.category_id,
        tag_names: tag_rows.into_iter().map(|row| row.name).collect(),
        status: article.status,
    }))
}

/// 保存文章（创建或更新），返回保存后的文章。
pub async fn save_article(pool: &db::Db, input: &SaveArticleInput) -> Result<Article, AppError> {
    let title = validate_title(&input.title)?;
    let summary = if input.summary.trim().is_empty() {
        derive_summary(&input.content_md)
    } else {
        validate_summary(&input.summary)?
    };
    let content_md = input.content_md.trim().to_string();
    if content_md.is_empty() {
        return Err(AppError::Validation("正文不能为空".to_string()));
    }

    if let Some(category_id) = input.category_id {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM categories WHERE id = ?")
            .bind(category_id)
            .fetch_one(pool)
            .await?;
        if count.0 == 0 {
            return Err(AppError::Validation("分类不存在".to_string()));
        }
    }

    if input.tag_names.len() > MAX_TAGS_PER_ARTICLE {
        return Err(AppError::Validation(format!(
            "标签不能超过 {MAX_TAGS_PER_ARTICLE} 个"
        )));
    }
    let tags = taxonomy::resolve_tags(pool, &input.tag_names).await?;

    let now = Utc::now();
    // 文章写入与标签关联在同一事务中，失败时不留下不完整记录。
    let mut tx = pool.begin().await?;
    let article_id = match input.id {
        None => {
            let published_at = if input.status.is_published() {
                Some(now)
            } else {
                None
            };
            let row: (i64,) = sqlx::query_as(
                "INSERT INTO articles
                     (title, summary, content_md, cover_path, status, category_id,
                      author_id, created_at, updated_at, published_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 RETURNING id",
            )
            .bind(&title)
            .bind(&summary)
            .bind(&content_md)
            .bind(&input.cover_path)
            .bind(input.status.as_str())
            .bind(input.category_id)
            .bind(input.author_id)
            .bind(now)
            .bind(now)
            .bind(published_at)
            .fetch_one(&mut *tx)
            .await?;
            row.0
        }
        Some(id) => {
            sqlx::query(
                "UPDATE articles
                 SET title = ?, summary = ?, content_md = ?, cover_path = ?,
                     status = ?, category_id = ?, updated_at = ?,
                     published_at = COALESCE(published_at, ?)
                 WHERE id = ?",
            )
            .bind(&title)
            .bind(&summary)
            .bind(&content_md)
            .bind(&input.cover_path)
            .bind(input.status.as_str())
            .bind(input.category_id)
            .bind(now)
            .bind(if input.status.is_published() {
                Some(now)
            } else {
                None
            })
            .bind(id)
            .execute(&mut *tx)
            .await?;
            let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM articles WHERE id = ?")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
            if count.0 == 0 {
                return Err(AppError::NotFound("文章".to_string()));
            }
            id
        }
    };

    // 重建标签关联。
    sqlx::query("DELETE FROM article_tags WHERE article_id = ?")
        .bind(article_id)
        .execute(&mut *tx)
        .await?;
    for tag in &tags {
        sqlx::query("INSERT INTO article_tags (article_id, tag_id) VALUES (?, ?)")
            .bind(article_id)
            .bind(tag.id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    fetch_article(pool, article_id)
        .await?
        .ok_or(AppError::Internal)
}

async fn fetch_article(pool: &db::Db, id: i64) -> Result<Option<Article>, AppError> {
    let row = sqlx::query_as::<_, ArticleRow>(
        "SELECT id, title, summary, content_md, cover_path, status, category_id,
                author_id, created_at, updated_at, published_at
         FROM articles WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(ArticleRow::into_article).transpose()
}

/// 删除文章（标签关联级联删除）。
pub async fn delete_article(pool: &db::Db, id: i64) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM articles WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("文章".to_string()));
    }
    Ok(())
}

/// 文章详情（公开访问：草稿仅管理员可见；已发布文章填加点赞/评论状态）。
pub async fn get_public_detail(
    pool: &db::Db,
    id: i64,
) -> Result<Option<ArticleDetailDto>, AppError> {
    let detail = get_detail(pool, id).await?;
    match detail {
        Some(mut d) if d.status.is_published() => {
            // 公开访问计入阅读量。
            sqlx::query("UPDATE articles SET view_count = view_count + 1 WHERE id = ?")
                .bind(d.id)
                .execute(pool)
                .await?;
            d.view_count += 1;
            let viewer = crate::application::auth::current_user(pool).await?;
            d.like_count = crate::application::like::count(pool, d.id).await?;
            d.liked_by_me = match &viewer {
                Some(user) => crate::application::like::liked_by(pool, d.id, user.id).await?,
                None => false,
            };
            d.comment_count = crate::application::comment::count(pool, d.id).await?;
            Ok(Some(d))
        }
        Some(d) => {
            let viewer = crate::application::auth::current_user(pool).await?;
            let is_admin = viewer.map(|u| u.role.is_admin()).unwrap_or(false);
            Ok(if is_admin { Some(d) } else { None })
        }
        None => Ok(None),
    }
}

/// 统计：文章总数与已发布数。
pub async fn count_articles(pool: &db::Db) -> Result<(i64, i64), AppError> {
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM articles")
        .fetch_one(pool)
        .await?;
    let published: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM articles WHERE status = 'published'")
            .fetch_one(pool)
            .await?;
    Ok((total.0, published.0))
}

/// 搜索已发布文章（标题 + 正文，不分大小写）。
pub async fn search(pool: &db::Db, query: &str, page: u32) -> Result<ArticlePageDto, AppError> {
    let keyword = format!("%{}%", query.trim());

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM articles
         WHERE status = 'published' AND (title LIKE ? ESCAPE '\\' OR content_md LIKE ? ESCAPE '\\')",
    )
    .bind(&keyword)
    .bind(&keyword)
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

    let mut qb = QueryBuilder::new(
        "SELECT a.id, a.title, a.summary, a.cover_path, a.status, a.published_at, a.updated_at,
                a.category_id, c.name AS category_name, c.slug AS category_slug
         FROM articles a
         LEFT JOIN categories c ON a.category_id = c.id
         WHERE a.status = 'published' AND (a.title LIKE ",
    );
    qb.push_bind(keyword.clone());
    qb.push(" ESCAPE '\\' OR a.content_md LIKE ");
    qb.push_bind(keyword);
    qb.push(" ESCAPE '\\') ORDER BY a.published_at DESC LIMIT ");

    qb.push_bind(PAGE_SIZE);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let rows = qb
        .build_query_as::<ArticleListItemRow>()
        .fetch_all(pool)
        .await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let tags = tags_of_article(pool, row.id).await?;
        items.push(build_summary_dto(row, tags)?);
    }

    Ok(ArticlePageDto {
        items,
        total: total.0,
        page,
        page_size,
        total_pages,
    })
}
