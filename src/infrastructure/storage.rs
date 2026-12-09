//! 文件上传存储（本地文件系统）。
//!
//! 上传文件写入 dioxus 静态资源目录（`public/uploads`），
//! 由 fullstack 静态服务直接通过 `/uploads/...` 提供访问。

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
/// 相对路径基于可执行文件所在目录解析（dioxus 的静态资源目录 `public/`
/// 位于可执行文件旁边），这样上传的文件可以直接通过 `/uploads/...` 访问。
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
