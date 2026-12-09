//! 统一错误类型。
//!
//! - 面向用户的信息写在 `Display` 中，不得泄露连接字符串、密钥等内部细节。
//! - 诊断信息通过日志输出。

/// 应用错误。
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// 资源不存在。
    #[error("{0} 不存在")]
    NotFound(String),

    /// 未登录。
    #[error("请先登录")]
    Unauthorized,

    /// 已登录但没有权限。
    #[error("没有权限执行此操作")]
    Forbidden,

    /// 输入校验失败，消息面向用户。
    #[error("{0}")]
    Validation(String),

    /// 唯一性冲突（如用户名、邮箱重复），消息面向用户。
    #[error("{0}")]
    Conflict(String),

    /// 数据库错误（内部信息，不直接展示）。
    #[cfg(not(target_arch = "wasm32"))]
    #[error("数据库操作失败")]
    Db(#[from] sqlx::Error),

    /// 数据库迁移失败。
    #[cfg(not(target_arch = "wasm32"))]
    #[error("数据库迁移失败")]
    Migration(#[from] sqlx::migrate::MigrateError),

    /// 文件读写错误。
    #[cfg(not(target_arch = "wasm32"))]
    #[error("文件操作失败")]
    Io(#[from] std::io::Error),

    /// 内部错误（不向用户展示细节）。
    #[error("服务器内部错误")]
    Internal,

    /// 外部服务错误（GitHub OAuth / SMTP 等，细节只进日志）。
    #[cfg(not(target_arch = "wasm32"))]
    #[error("外部服务调用失败")]
    External(String),
}

impl AppError {
    /// 面向用户的错误消息。
    pub fn user_message(&self) -> String {
        self.to_string()
    }

    /// 映射为 HTTP 状态码（用于 ServerFnError）。
    pub fn status_code(&self) -> u16 {
        match self {
            AppError::Unauthorized => 401,
            AppError::Forbidden => 403,
            AppError::NotFound(_) => 404,
            AppError::Validation(_) => 422,
            AppError::Conflict(_) => 409,
            AppError::Internal => 500,
            #[cfg(not(target_arch = "wasm32"))]
            AppError::Db(_) | AppError::Io(_) | AppError::Migration(_) | AppError::External(_) => {
                500
            }
        }
    }
}
