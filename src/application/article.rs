//! 文章数据访问与用例。

use chrono::Utc;
use sqlx::Arguments as _;
use sqlx::FromRow;

/// SQL 构造器：`$n` 占位符 + AnyArguments（兼容 SQLite 与 PostgreSQL 的 Any 驱动，
/// sqlx Any 不会为 PostgreSQL 重写 `?` 占位符）。
struct SqlBuilder {
    sql: String,
    args: sqlx::any::AnyArguments,
    index: i64,
}

impl SqlBuilder {
    fn new(sql: &str) -> Self {
        Self {
            sql: sql.to_string(),
            args: sqlx::any::AnyArguments::default(),
            index: 0,
        }
    }

    fn push(&mut self, fragment: &str) {
        self.sql.push_str(fragment);
    }

    fn bind<T>(&mut self, value: T) -> Result<&mut Self, AppError>
    where
        T: for<'a> sqlx::Encode<'a, sqlx::Any> + sqlx::Type<sqlx::Any>,
    {
        self.index += 1;
        self.sql.push_str(&format!(" ${}", self.index));
        self.args.add(value).map_err(|err| {
            dioxus_logger::tracing::warn!("bind argument failed: {err}");
            AppError::Internal
        })?;
        Ok(self)
    }

    fn finish(self) -> (String, sqlx::any::AnyArguments) {
        (self.sql, self.args)
    }
}

use crate::application::taxonomy;
use crate::domain::article::{
    derive_summary, validate_summary, validate_title, Article, ArticleDetailDto, ArticleEditDto,
    ArticlePageDto, ArticleStatus, ArticleSummaryDto, SaveArticleInput, PAGE_SIZE,
};
use crate::domain::taxonomy::TermDto;
use crate::domain::user::User;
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
    created_at: String,
    updated_at: String,
    published_at: Option<String>,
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
            created_at: db::ts_decode(&self.created_at)?,
            updated_at: db::ts_decode(&self.updated_at)?,
            published_at: self
                .published_at
                .as_deref()
                .map(db::ts_decode)
                .transpose()?,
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
    published_at: Option<String>,
    updated_at: String,
    category_id: Option<i64>,
    category_name: Option<String>,
    category_slug: Option<String>,
    author_name: String,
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
    updated_at: String,
    published_at: Option<String>,
    author_name: String,
    author_username: String,
    category_name: Option<String>,
    category_slug: Option<String>,
}

/// 文章作者 ID（不存在返回 None）。
pub async fn author_of(pool: &db::Db, id: i64) -> Result<Option<i64>, AppError> {
    let row: Option<(i64,)> = sqlx::query_as("SELECT author_id FROM articles WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|(author_id,)| author_id))
}

/// 用户是否可管理该文章（作者本人或管理员）。
pub fn can_manage(user: &User, article_author_id: i64) -> bool {
    user.is_admin() || user.id == article_author_id
}

/// 查询文章的标签。
async fn tags_of_article(pool: &db::Db, article_id: i64) -> Result<Vec<TermDto>, AppError> {
    let rows = sqlx::query_as::<_, TagNameRow>(
        "SELECT t.id, t.name, t.slug
         FROM tags t
         JOIN article_tags at ON at.tag_id = t.id
         WHERE at.article_id = $1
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
    let published_at = row.published_at.as_deref().map(db::ts_decode).transpose()?;
    let scheduled =
        status.is_published() && published_at.map(|at| at > Utc::now()).unwrap_or(false);
    Ok(ArticleSummaryDto {
        id: row.id,
        title: row.title,
        summary: row.summary,
        cover_path: row.cover_path,
        category,
        tags,
        status,
        published_at,
        updated_at: db::ts_decode(&row.updated_at)?,
        scheduled,
        author_name: row.author_name,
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

    let mut qb = SqlBuilder::new(
        "SELECT a.id, a.title, a.summary, a.cover_path, a.status, a.published_at, a.updated_at,
                a.category_id, c.name AS category_name, c.slug AS category_slug,
                u.display_name AS author_name
         FROM articles a
         LEFT JOIN categories c ON a.category_id = c.id
         JOIN users u ON a.author_id = u.id
         WHERE a.status = 'published'",
    );
    qb.push(" AND (a.published_at IS NULL OR a.published_at <= ");
    qb.bind(db::ts_encode(&Utc::now()))?;
    qb.push(")");
    if let Some(slug) = category_slug {
        qb.push(" AND c.slug = ");
        qb.bind(slug.to_string())?;
    }
    if let Some(tag_slug) = tag_slug {
        qb.push(
            " AND EXISTS (SELECT 1 FROM article_tags x JOIN tags t ON t.id = x.tag_id
                          WHERE x.article_id = a.id AND t.slug = ",
        );
        qb.bind(tag_slug.to_string())?;
        qb.push(")");
    }
    qb.push(" ORDER BY a.published_at DESC LIMIT ");
    qb.bind(PAGE_SIZE)?;
    qb.push(" OFFSET ");
    qb.bind(offset)?;

    let (sql, args) = qb.finish();
    let rows = sqlx::query_as_with::<_, ArticleListItemRow, _>(sqlx::AssertSqlSafe(sql), args)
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
    let mut qb = SqlBuilder::new(
        "SELECT COUNT(*)
         FROM articles a
         LEFT JOIN categories c ON a.category_id = c.id
         WHERE a.status = 'published'",
    );
    // 定时发布：发布时间在未来时暂不公开可见。
    qb.push(" AND (a.published_at IS NULL OR a.published_at <= ");
    qb.bind(db::ts_encode(&Utc::now()))?;
    qb.push(")");
    if let Some(slug) = category_slug {
        qb.push(" AND c.slug = ");
        qb.bind(slug.to_string())?;
    }
    if let Some(tag_slug) = tag_slug {
        qb.push(
            " AND EXISTS (SELECT 1 FROM article_tags x JOIN tags t ON t.id = x.tag_id
                          WHERE x.article_id = a.id AND t.slug = ",
        );
        qb.bind(tag_slug.to_string())?;
        qb.push(")");
    }
    let (sql, args) = qb.finish();
    let row: (i64,) = sqlx::query_as_with::<_, (i64,), _>(sqlx::AssertSqlSafe(sql), args)
        .fetch_one(pool)
        .await?;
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
         WHERE a.id = $1",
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
        published_at: row.published_at.as_deref().map(db::ts_decode).transpose()?,
        updated_at: db::ts_decode(&row.updated_at)?,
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
    author_id: Option<i64>,
    page: u32,
) -> Result<ArticlePageDto, AppError> {
    let total = {
        let mut qb = SqlBuilder::new("SELECT COUNT(*) FROM articles a");
        let mut has_where = false;
        if let Some(status) = status {
            qb.push(" WHERE a.status = ");
            qb.bind(status.as_str().to_string())?;
            has_where = true;
        }
        if let Some(author_id) = author_id {
            if has_where {
                qb.push(" AND ");
            } else {
                qb.push(" WHERE ");
            }
            qb.push("a.author_id = ");
            qb.bind(author_id)?;
        }
        let (sql, args) = qb.finish();
        let row: (i64,) = sqlx::query_as_with::<_, (i64,), _>(sqlx::AssertSqlSafe(sql), args)
            .fetch_one(pool)
            .await?;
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

    let mut qb = SqlBuilder::new(
        "SELECT a.id, a.title, a.summary, a.cover_path, a.status, a.published_at, a.updated_at,
                a.category_id, c.name AS category_name, c.slug AS category_slug,
                u.display_name AS author_name
         FROM articles a
         LEFT JOIN categories c ON a.category_id = c.id
         JOIN users u ON a.author_id = u.id",
    );
    let mut has_where = false;
    if let Some(status) = status {
        qb.push(" WHERE a.status = ");
        qb.bind(status.as_str().to_string())?;
        has_where = true;
    }
    if let Some(author_id) = author_id {
        if has_where {
            qb.push(" AND ");
        } else {
            qb.push(" WHERE ");
        }
        qb.push("a.author_id = ");
        qb.bind(author_id)?;
    }
    qb.push(" ORDER BY a.updated_at DESC LIMIT ");
    qb.bind(PAGE_SIZE)?;
    qb.push(" OFFSET ");
    qb.bind(offset)?;

    let (sql, args) = qb.finish();
    let rows = sqlx::query_as_with::<_, ArticleListItemRow, _>(sqlx::AssertSqlSafe(sql), args)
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
         FROM articles WHERE id = $1",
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
         WHERE at.article_id = $1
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
        published_at: article.published_at,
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
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM categories WHERE id = $1")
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
                Some(input.publish_at.unwrap_or(now))
            } else {
                None
            };
            let row: (i64,) = sqlx::query_as(
                "INSERT INTO articles
                     (title, summary, content_md, cover_path, status, category_id,
                      author_id, created_at, updated_at, published_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
                 RETURNING id",
            )
            .bind(&title)
            .bind(&summary)
            .bind(&content_md)
            .bind(&input.cover_path)
            .bind(input.status.as_str())
            .bind(input.category_id)
            .bind(input.author_id)
            .bind(db::ts_encode(&now))
            .bind(db::ts_encode(&now))
            .bind(published_at.map(|at| db::ts_encode(&at)))
            .fetch_one(&mut *tx)
            .await?;
            row.0
        }
        Some(id) => {
            // 读取原发布时间：改回草稿时保持；显式定时时间优先。
            let existing: Option<(Option<String>,)> =
                sqlx::query_as("SELECT published_at FROM articles WHERE id = $1")
                    .bind(id)
                    .fetch_optional(&mut *tx)
                    .await?;
            let Some((existing_published,)) = existing else {
                return Err(AppError::NotFound("文章".to_string()));
            };
            let desired_published: Option<String> = if input.status.is_published() {
                let fallback = existing_published
                    .as_deref()
                    .and_then(|value| db::ts_decode(value).ok())
                    .unwrap_or(now);
                Some(db::ts_encode(&input.publish_at.unwrap_or(fallback)))
            } else {
                existing_published
            };
            sqlx::query(
                "UPDATE articles
                 SET title = $1, summary = $2, content_md = $3, cover_path = $4,
                     status = $5, category_id = $6, updated_at = $7,
                     published_at = $8
                 WHERE id = $9",
            )
            .bind(&title)
            .bind(&summary)
            .bind(&content_md)
            .bind(&input.cover_path)
            .bind(input.status.as_str())
            .bind(input.category_id)
            .bind(db::ts_encode(&now))
            .bind(desired_published)
            .bind(id)
            .execute(&mut *tx)
            .await?;
            id
        }
    };

    // 重建标签关联。
    sqlx::query("DELETE FROM article_tags WHERE article_id = $1")
        .bind(article_id)
        .execute(&mut *tx)
        .await?;
    for tag in &tags {
        sqlx::query("INSERT INTO article_tags (article_id, tag_id) VALUES ($1, $2)")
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
         FROM articles WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(ArticleRow::into_article).transpose()
}

/// 删除文章（标签关联级联删除）。
pub async fn delete_article(pool: &db::Db, id: i64) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM articles WHERE id = $1")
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
        // 已发布且发布时间已到 => 公开可见。
        Some(mut d)
            if d.status.is_published()
                && d.published_at.map(|at| at <= Utc::now()).unwrap_or(true) =>
        {
            // 公开访问计入阅读量。
            sqlx::query("UPDATE articles SET view_count = view_count + 1 WHERE id = $1")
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
         WHERE status = 'published' AND (published_at IS NULL OR published_at <= $1)
           AND (title LIKE $2 ESCAPE '\\' OR content_md LIKE $3 ESCAPE '\\')",
    )
    .bind(db::ts_encode(&Utc::now()))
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

    let mut qb = SqlBuilder::new(
        "SELECT a.id, a.title, a.summary, a.cover_path, a.status, a.published_at, a.updated_at,
                a.category_id, c.name AS category_name, c.slug AS category_slug,
                u.display_name AS author_name
         FROM articles a
         LEFT JOIN categories c ON a.category_id = c.id
         JOIN users u ON a.author_id = u.id
         WHERE a.status = 'published' AND (a.published_at IS NULL OR a.published_at <= ",
    );
    qb.bind(db::ts_encode(&Utc::now()))?;
    qb.push(") AND (a.title LIKE ");
    qb.bind(keyword.clone())?;
    qb.push(" ESCAPE '\\' OR a.content_md LIKE ");
    qb.bind(keyword)?;
    qb.push(" ESCAPE '\\') ORDER BY a.published_at DESC LIMIT ");

    qb.bind(PAGE_SIZE)?;
    qb.push(" OFFSET ");
    qb.bind(offset)?;

    let (sql, args) = qb.finish();
    let rows = sqlx::query_as_with::<_, ArticleListItemRow, _>(sqlx::AssertSqlSafe(sql), args)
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
