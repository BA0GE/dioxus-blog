//! SQLite 数据库连接与迁移。

use std::path::Path;
use std::str::FromStr;
use std::sync::LazyLock;

use dioxus_logger::tracing;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::SqlitePool;
use tokio::sync::OnceCell;

use crate::config;
use crate::error::AppError;

/// 全局连接池类型。
pub type Db = SqlitePool;

static POOL: LazyLock<OnceCell<Db>> = LazyLock::new(OnceCell::new);

/// 获取全局连接池，首次调用时创建、执行迁移并写入初始管理员。
pub async fn pool() -> Result<&'static Db, AppError> {
    POOL.get_or_try_init(init).await
}

async fn init() -> Result<Db, AppError> {
    let cfg = config::current();
    ensure_parent_dir(&cfg.database_url)?;

    let options = SqliteConnectOptions::from_str(&cfg.database_url)?
        .create_if_missing(true)
        // WAL 模式提升并发读写能力。
        .journal_mode(SqliteJournalMode::Wal)
        // 外键约束默认关闭，逐连接开启。
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await?;

    // 执行数据库迁移。
    sqlx::migrate!("./migrations").run(&pool).await?;

    // 初始管理员种子：失败只记录日志，不阻塞启动。
    match crate::application::auth::seed_admin(&pool).await {
        Ok(true) => tracing::info!("seeded initial admin user"),
        Ok(false) => {}
        Err(e) => tracing::warn!("admin seed skipped: {e}"),
    }

    Ok(pool)
}

/// 测试用：单连接内存数据库（所有连接共享同一个库）。
pub async fn in_memory_pool() -> Result<Db, AppError> {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")?.foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// 对 `sqlite://path` 形式的连接地址，确保父目录存在。
fn ensure_parent_dir(database_url: &str) -> Result<(), AppError> {
    let path = database_url
        .strip_prefix("sqlite://")
        .unwrap_or(database_url);
    let path = path.split('?').next().unwrap_or(path);
    if path.is_empty() || path == ":memory:" {
        return Ok(());
    }
    let parent = Path::new(path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty());
    if let Some(parent) = parent {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}
