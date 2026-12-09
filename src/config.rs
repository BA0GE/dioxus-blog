//! 运行配置：全部来自环境变量，提供合理默认值。

use std::path::PathBuf;
use std::sync::OnceLock;

/// 应用运行配置。
#[derive(Clone, Debug)]
pub struct Config {
    /// SQLite 连接地址。
    pub database_url: String,
    /// 上传文件存储目录。
    pub upload_dir: PathBuf,
    /// 初始管理员用户名（仅数据库为空时使用）。
    pub admin_username: Option<String>,
    /// 初始管理员密码（仅数据库为空时使用）。
    pub admin_password: Option<String>,
    /// Session Cookie 名称。
    pub session_cookie_name: String,
    /// 站点公开地址（RSS/og 链接用）。
    pub site_url: String,
}

fn env_nonempty(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl Config {
    /// 从环境变量构建配置，缺失时使用默认值。
    pub fn from_env() -> Self {
        Self {
            database_url: env_nonempty("DATABASE_URL")
                .unwrap_or_else(|| "sqlite://data/blog.db?mode=rwc".to_string()),
            upload_dir: PathBuf::from(
                env_nonempty("UPLOAD_DIR").unwrap_or_else(|| "uploads".to_string()),
            ),
            admin_username: env_nonempty("ADMIN_USERNAME"),
            admin_password: env_nonempty("ADMIN_PASSWORD"),
            session_cookie_name: env_nonempty("SESSION_COOKIE_NAME")
                .unwrap_or_else(|| "blog_session".to_string()),
            site_url: env_nonempty("SITE_URL")
                .unwrap_or_else(|| "http://localhost:8080".to_string()),
        }
    }
}

/// 全局配置（进程内只读取一次）。
pub fn current() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(Config::from_env)
}
