//! 服务端函数（Server Functions）：页面与客户端调用的 API。
//!
//! 注意：`#[server]` 函数体仅在服务端编译，客户端编译为 fetch 桩。

use dioxus::prelude::*;

use crate::domain::article::{
    AdminStatsDto, ArticleDetailDto, ArticlePageDto, EditorDataDto, ImportResultDto, LikeStateDto,
    ListingDataDto, SaveArticleForm,
};
use crate::domain::comment::CommentDto;
use crate::domain::taxonomy::TermDto;
use crate::domain::user::{UserDto, UserPublic};
use crate::error::AppError;

/// AppError 转换为 ServerFnError（携带状态码与用户消息）。
pub fn sf_err(err: AppError) -> ServerFnError {
    ServerFnError::ServerError {
        message: err.user_message(),
        code: err.status_code(),
        details: None,
    }
}

/// 提取面向用户的错误消息。
pub fn friendly_message(err: &ServerFnError) -> String {
    match err {
        ServerFnError::ServerError { message, .. } => message.clone(),
        other => other.to_string(),
    }
}

/// 挂起（等待）服务端函数 Resource 完成并读取结果。
///
/// 适用于返回 `Result<Option<P>, ServerFnError>` 的服务端函数：
///
/// - `Ok(Some(payload))`：有数据。
/// - `Ok(None)`：无数据。
/// - `Err`：仍在挂起或渲染错误，由调用方向上传播。
pub fn suspend_resource<P>(
    resource: &Resource<Result<Option<P>, ServerFnError>>,
) -> Result<Option<Option<P>>, RenderError>
where
    P: Clone,
{
    let signal = resource.suspend()?;
    Ok(match signal() {
        Ok(inner) => Some(inner.clone()),
        Err(_) => Some(None),
    })
}

/// 挂起（等待）返回非 Option 结果的服务端函数。
///
/// 服务端函数错误会转换为 `RenderError` 向最近的错误边界传播。
pub fn suspend_value<T>(resource: &Resource<Result<T, ServerFnError>>) -> Result<T, RenderError>
where
    T: Clone,
{
    let signal = resource.suspend()?;
    Ok(signal()?.clone())
}

// ---------- 认证 ----------

/// 注册新用户并登录。
#[server]
pub async fn register_user(
    username: String,
    email: String,
    password: String,
) -> Result<UserDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::register(pool, &username, &email, &password)
        .await
        .map_err(sf_err)
}

/// 登录。
#[server]
pub async fn login_user(identifier: String, password: String) -> Result<UserDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::login(pool, &identifier, &password)
        .await
        .map_err(sf_err)
}

/// 退出登录。
#[server]
pub async fn logout_user() -> Result<(), ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::logout(pool).await.map_err(sf_err)
}

/// 当前登录用户（未登录返回 None）。
#[server]
pub async fn get_current_user() -> Result<Option<UserDto>, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::current_user(pool)
        .await
        .map_err(sf_err)
}

/// 更新当前用户资料。
#[server]
pub async fn update_profile(display_name: String, bio: String) -> Result<UserDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::update_profile(pool, &display_name, &bio)
        .await
        .map_err(sf_err)
}

/// 按用户名查看公开资料。
#[server]
pub async fn get_user_profile(username: String) -> Result<Option<UserPublic>, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let found = crate::application::user::fetch_by_username(pool, &username)
        .await
        .map_err(sf_err)?;
    Ok(found.as_ref().map(UserPublic::from))
}

// ---------- 文章（公开） ----------

/// 首页/分类页/标签页数据：文章列表 + 分类/标签导航。
#[server]
pub async fn get_listing_data(
    page: Option<u32>,
    category: Option<String>,
    tag: Option<String>,
) -> Result<ListingDataDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let articles = crate::application::article::list_published(
        pool,
        page.unwrap_or(1),
        category.as_deref(),
        tag.as_deref(),
    )
    .await
    .map_err(sf_err)?;
    let categories = crate::application::taxonomy::list_categories(pool)
        .await
        .map_err(sf_err)?;
    let tags = crate::application::taxonomy::list_tags(pool)
        .await
        .map_err(sf_err)?;
    Ok(ListingDataDto {
        articles,
        categories: categories.iter().map(TermDto::from).collect(),
        tags: tags.iter().map(TermDto::from).collect(),
    })
}

/// 文章详情（公开）。
#[server]
pub async fn get_article_detail(id: i64) -> Result<Option<ArticleDetailDto>, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::article::get_public_detail(pool, id)
        .await
        .map_err(sf_err)
}

// ---------- 评论 ----------

/// 文章评论列表。
#[server]
pub async fn get_comments(article_id: i64) -> Result<Vec<CommentDto>, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let viewer = match crate::application::auth::current_session_token() {
        Some(token) => crate::application::auth::user_from_token(pool, &token)
            .await
            .map_err(sf_err)?,
        None => None,
    };
    crate::application::comment::list_for_article(pool, article_id, viewer.as_ref())
        .await
        .map_err(sf_err)
}

/// 发表评论（需要登录）。
#[server]
pub async fn add_comment(article_id: i64, content: String) -> Result<CommentDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let user = crate::application::auth::require_user(pool)
        .await
        .map_err(sf_err)?;
    crate::application::comment::add(pool, article_id, &user, &content)
        .await
        .map_err(sf_err)
}

/// 删除评论（本人或管理员）。
#[server]
pub async fn delete_comment(id: i64) -> Result<(), ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let user = crate::application::auth::require_user(pool)
        .await
        .map_err(sf_err)?;
    crate::application::comment::delete(pool, id, &user)
        .await
        .map_err(sf_err)
}

// ---------- 点赞 ----------

/// 切换文章点赞状态（需要登录）。
#[server]
pub async fn toggle_like(article_id: i64) -> Result<LikeStateDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let user = crate::application::auth::require_user(pool)
        .await
        .map_err(sf_err)?;
    crate::application::like::toggle(pool, article_id, &user)
        .await
        .map_err(sf_err)
}

// ---------- 搜索 ----------

/// 搜索已发布文章（标题 + 正文）。
#[server]
pub async fn search_articles(
    q: String,
    page: Option<u32>,
) -> Result<ArticlePageDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::article::search(pool, &q, page.unwrap_or(1))
        .await
        .map_err(sf_err)
}

// ---------- 头像与导入（上传） ----------

/// 更新当前用户头像，返回更新后的用户信息。
#[server]
pub async fn update_avatar(filename: String, bytes: Vec<u8>) -> Result<UserDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let user = crate::application::auth::require_user(pool)
        .await
        .map_err(sf_err)?;
    let path = crate::infrastructure::storage::save_upload(&filename, &bytes).map_err(sf_err)?;
    let updated = crate::application::user::update_profile(
        pool,
        user.id,
        &user.display_name,
        &user.bio,
        Some(&path),
    )
    .await
    .map_err(sf_err)?;
    crate::application::auth::invalidate_user_cache();
    Ok(UserDto::from(&updated))
}

/// 管理后台：上传文章封面图片，返回 URL 路径。
#[server]
pub async fn admin_upload_image(filename: String, bytes: Vec<u8>) -> Result<String, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    crate::infrastructure::storage::save_upload(&filename, &bytes).map_err(sf_err)
}

/// 管理后台：导入 Markdown 文件为草稿文章。
#[server]
pub async fn admin_import_markdown(
    filename: String,
    content: String,
) -> Result<ImportResultDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let admin = crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    crate::application::import::import_article(pool, admin.id, &filename, &content)
        .await
        .map_err(sf_err)
}

// ---------- 文章（管理后台） ----------

/// 管理后台文章列表。
#[server]
pub async fn admin_list_articles(
    page: Option<u32>,
    status: Option<String>,
) -> Result<ArticlePageDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    use crate::domain::article::ArticleStatus;
    let status = match status.as_deref() {
        None => None,
        Some(value) => Some(
            ArticleStatus::parse(value)
                .ok_or_else(|| sf_err(AppError::Validation("状态参数无效".to_string())))?,
        ),
    };
    crate::application::article::admin_list(pool, status, page.unwrap_or(1))
        .await
        .map_err(sf_err)
}

/// 管理后台编辑器数据（文章 + 分类列表）。
#[server]
pub async fn admin_editor_data(article_id: Option<i64>) -> Result<EditorDataDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    let article = match article_id {
        Some(id) => crate::application::article::get_for_edit(pool, id)
            .await
            .map_err(sf_err)?,
        None => None,
    };
    let categories = crate::application::taxonomy::list_categories(pool)
        .await
        .map_err(sf_err)?;
    Ok(EditorDataDto {
        article,
        categories: categories.iter().map(TermDto::from).collect(),
    })
}

/// 管理后台保存文章（创建或更新），返回文章 ID。
#[server]
pub async fn admin_save_article(input: SaveArticleForm) -> Result<i64, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    let admin = crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    use crate::domain::article::{ArticleStatus, SaveArticleInput};
    let article = crate::application::article::save_article(
        pool,
        &SaveArticleInput {
            id: input.id,
            title: input.title,
            summary: input.summary,
            content_md: input.content_md,
            cover_path: input.cover_path,
            category_id: input.category_id,
            tag_names: input.tag_names,
            status: if input.published {
                ArticleStatus::Published
            } else {
                ArticleStatus::Draft
            },
            author_id: admin.id,
        },
    )
    .await
    .map_err(sf_err)?;
    Ok(article.id)
}

/// 管理后台删除文章。
#[server]
pub async fn admin_delete_article(id: i64) -> Result<(), ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    crate::application::article::delete_article(pool, id)
        .await
        .map_err(sf_err)
}

// ---------- 分类与标签（管理后台） ----------

/// 管理后台：全部分类与标签。
#[server]
pub async fn admin_terms() -> Result<(Vec<TermDto>, Vec<TermDto>), ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    let categories = crate::application::taxonomy::list_categories(pool)
        .await
        .map_err(sf_err)?;
    let tags = crate::application::taxonomy::list_tags(pool)
        .await
        .map_err(sf_err)?;
    Ok((
        categories.iter().map(TermDto::from).collect(),
        tags.iter().map(TermDto::from).collect(),
    ))
}

/// 管理后台统计。
#[server]
pub async fn admin_stats() -> Result<AdminStatsDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    let (articles_total, articles_published) = crate::application::article::count_articles(pool)
        .await
        .map_err(sf_err)?;
    let categories = crate::application::taxonomy::count_categories(pool)
        .await
        .map_err(sf_err)?;
    let tags = crate::application::taxonomy::count_tags(pool)
        .await
        .map_err(sf_err)?;
    let users = crate::application::user::count(pool)
        .await
        .map_err(sf_err)?;
    let comments = crate::application::comment::count_all(pool)
        .await
        .map_err(sf_err)?;
    let likes = crate::application::like::count_all(pool)
        .await
        .map_err(sf_err)?;
    let views_total: (i64,) = sqlx::query_as("SELECT COALESCE(SUM(view_count), 0) FROM articles")
        .fetch_one(pool)
        .await
        .map_err(AppError::from)
        .map_err(sf_err)?;
    Ok(AdminStatsDto {
        articles_total,
        articles_published,
        categories,
        tags,
        users,
        comments,
        likes,
        views_total: views_total.0,
    })
}

/// 创建分类。
#[server]
pub async fn admin_create_category(name: String) -> Result<TermDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    let category = crate::application::taxonomy::create_category(pool, &name)
        .await
        .map_err(sf_err)?;
    Ok(TermDto::from(&category))
}

/// 删除分类。
#[server]
pub async fn admin_delete_category(id: i64) -> Result<(), ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    crate::application::taxonomy::delete_category(pool, id)
        .await
        .map_err(sf_err)
}

/// 创建标签。
#[server]
pub async fn admin_create_tag(name: String) -> Result<TermDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    let tag = crate::application::taxonomy::create_tag(pool, &name)
        .await
        .map_err(sf_err)?;
    Ok(TermDto::from(&tag))
}

/// 删除标签。
#[server]
pub async fn admin_delete_tag(id: i64) -> Result<(), ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    crate::application::taxonomy::delete_tag(pool, id)
        .await
        .map_err(sf_err)
}

/// 管理后台评论列表（分页）。
#[server]
pub async fn admin_list_comments(
    page: Option<u32>,
) -> Result<crate::domain::comment::CommentAdminPageDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    crate::application::comment::admin_list(pool, page.unwrap_or(1))
        .await
        .map_err(sf_err)
}

/// 管理后台用户列表（分页）。
#[server]
pub async fn admin_list_users(
    page: Option<u32>,
) -> Result<crate::domain::user::UserAdminPageDto, ServerFnError> {
    let pool = crate::infrastructure::db::pool().await.map_err(sf_err)?;
    crate::application::auth::require_admin(pool)
        .await
        .map_err(sf_err)?;
    crate::application::user::admin_list(pool, page.unwrap_or(1))
        .await
        .map_err(sf_err)
}

// ---------- RSS 与上传（自定义路由 handler） ----------

/// RSS feed handler（`GET /rss.xml`）。
#[cfg(feature = "server")]
pub async fn rss_feed_handler() -> dioxus::fullstack::axum::response::Response {
    use dioxus::fullstack::axum::response::IntoResponse;

    let Ok(pool) = crate::infrastructure::db::pool().await else {
        return (
            dioxus::fullstack::axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "db unavailable",
        )
            .into_response();
    };
    match crate::application::rss::build_feed(pool, &crate::config::current().site_url).await {
        Ok(xml) => (
            [(
                dioxus::fullstack::axum::http::header::CONTENT_TYPE,
                crate::application::rss::CONTENT_TYPE,
            )],
            xml,
        )
            .into_response(),
        Err(_) => (
            dioxus::fullstack::axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "feed error",
        )
            .into_response(),
    }
}

// ---------- Markdown 预览 ----------

/// 渲染 Markdown 预览（管理后台编辑器使用）。
#[server]
pub async fn render_preview(content: String) -> Result<String, ServerFnError> {
    Ok(crate::infrastructure::markdown::render_markdown(&content))
}
