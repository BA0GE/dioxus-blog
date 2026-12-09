//! 文件上传存储（本地文件系统）。
//!
//! 上传文件写入可执行文件旁的 `uploads/` 目录，由自定义 axum 路由
//! `/uploads/{key}` 逐请求读盘提供（启动后新上传立即可见）。

use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::config;
use crate::error::AppError;

/// 单个上传文件大小上限（2 MB）。
pub const MAX_UPLOAD_SIZE: usize = 2 * 1024 * 1024;

/// 允许的上传扩展名。
pub const ALLOWED_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "avif"];

/// 校验并保存上传文件，返回可访问的 URL 路径（如 `/uploads/xxx.png`）。
///
/// 文件名由 UUID 生成，避免路径穿越与命名冲突。
pub fn save_upload(filename: &str, bytes: &[u8]) -> Result<String, AppError> {
    let extension = Path::new(filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
        .ok_or_else(|| AppError::Validation("无法识别文件类型".to_string()))?;

    if !ALLOWED_EXTENSIONS.contains(&extension.as_str()) {
        return Err(AppError::Validation(format!(
            "不支持的文件类型 .{extension}（支持 {}）",
            ALLOWED_EXTENSIONS.join(", ")
        )));
    }

    if bytes.is_empty() {
        return Err(AppError::Validation("文件内容为空".to_string()));
    }
    if bytes.len() > MAX_UPLOAD_SIZE {
        return Err(AppError::Validation(format!(
            "文件过大（上限 {} KB）",
            MAX_UPLOAD_SIZE / 1024
        )));
    }

    let dir = upload_dir();
    std::fs::create_dir_all(&dir)?;

    let name = format!("{}.{}", Uuid::new_v4().simple(), extension);
    std::fs::write(dir.join(&name), bytes)?;

    Ok(format!("/uploads/{name}"))
}

/// 上传目录。
///
/// 相对路径基于可执行文件所在目录解析（与 dioxus 的 `public/` 同级），
/// 由自定义路由 `/uploads/{key}` 提供服务。
pub fn upload_dir() -> PathBuf {
    let dir = config::current().upload_dir.clone();
    if dir.is_absolute() {
        return dir;
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|parent| parent.join(&dir)))
        .unwrap_or(dir)
}

/// 上传文件的 axum handler（自定义路由 `/uploads/{key}`）。
///
/// 每次请求读盘：启动后新上传的文件立即可见（不依赖静态目录枚举）。
#[cfg(feature = "server")]
pub async fn upload_route_handler(
    dioxus::fullstack::axum::extract::Path(key): dioxus::fullstack::axum::extract::Path<String>,
) -> dioxus::fullstack::axum::response::Response {
    use dioxus::fullstack::axum::response::IntoResponse;

    // 只允许安全的文件名字符，防止路径穿越。
    let safe = !key.is_empty()
        && key.len() < 128
        && !key.contains("..")
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_');

    let not_found = || {
        (
            dioxus::fullstack::axum::http::StatusCode::NOT_FOUND,
            "Not Found",
        )
            .into_response()
    };

    if !safe {
        return not_found();
    }

    let bytes = match std::fs::read(upload_dir().join(&key)) {
        Ok(bytes) => bytes,
        Err(_) => return not_found(),
    };

    let content_type = match key.rsplit_once('.').map(|(_, ext)| ext) {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        _ => "application/octet-stream",
    };

    (
        [(
            dioxus::fullstack::axum::http::header::CONTENT_TYPE,
            content_type,
        )],
        bytes,
    )
        .into_response()
}
