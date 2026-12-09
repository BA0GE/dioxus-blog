//! 服务端函数（Server Functions）：页面与客户端调用的 API。
//!
//! 注意：`#[server]` 函数体仅在服务端编译，客户端编译为 fetch 桩。

use dioxus::prelude::*;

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
