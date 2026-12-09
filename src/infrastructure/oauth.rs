//! GitHub OAuth 第三方登录。
//!
//! 流程：`/auth/github` 重定向到 GitHub 授权页 →
//! 回调 `/auth/github/callback?code=...` 交换 token 并拉取资料 →
//! upsert 用户并写入 Session。

use dioxus_logger::tracing;

use crate::error::AppError;

/// GitHub 用户公开资料。
#[derive(Clone, Debug)]
pub struct GithubProfile {
    pub id: String,
    pub login: String,
    pub name: Option<String>,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
}

const AUTHORIZE_URL: &str = "https://github.com/login/oauth/authorize";
const TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
const API_USER_URL: &str = "https://api.github.com/user";
const SCOPE: &str = "read:user user:email";

/// 授权页地址。
pub fn authorize_url(client_id: &str) -> String {
    format!("{AUTHORIZE_URL}?client_id={client_id}&scope={SCOPE}")
}

/// 用授权码交换 access token。
pub async fn exchange_code(
    client_id: &str,
    client_secret: &str,
    code: &str,
) -> Result<String, AppError> {
    let client = reqwest::Client::new();
    let response = client
        .post(TOKEN_URL)
        .header("Accept", "application/json")
        .query(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("code", code),
        ])
        .send()
        .await
        .map_err(|err| {
            tracing::warn!("github token request failed: {err}");
            AppError::External("github token request".to_string())
        })?;
    let json: serde_json::Value = response.json().await.map_err(|err| {
        tracing::warn!("github token response failed: {err}");
        AppError::External("github token response".to_string())
    })?;
    json.get("access_token")
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .ok_or_else(|| {
            tracing::warn!("github token response missing access_token");
            AppError::External("github access token".to_string())
        })
}

/// 拉取 GitHub 用户资料。
pub async fn fetch_profile(access_token: &str) -> Result<GithubProfile, AppError> {
    let client = reqwest::Client::new();
    let response = client
        .get(API_USER_URL)
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", format!("Bearer {access_token}"))
        .send()
        .await
        .map_err(|err| {
            tracing::warn!("github user request failed: {err}");
            AppError::External("github user request".to_string())
        })?;
    let json: serde_json::Value = response.json().await.map_err(|err| {
        tracing::warn!("github user response failed: {err}");
        AppError::External("github user response".to_string())
    })?;

    let id = json
        .get("id")
        .and_then(|value| value.as_i64())
        .map(|id| id.to_string())
        .ok_or_else(|| AppError::External("github user id".to_string()))?;
    let login = json
        .get("login")
        .and_then(|value| value.as_str())
        .unwrap_or("github-user")
        .to_string();
    let str_field = |key: &str| {
        json.get(key)
            .and_then(|value| value.as_str())
            .map(str::to_string)
    };

    Ok(GithubProfile {
        id,
        login,
        name: str_field("name"),
        email: str_field("email"),
        avatar_url: str_field("avatar_url"),
    })
}
