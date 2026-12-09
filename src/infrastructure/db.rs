//! 数据库连接与迁移（SQLite / PostgreSQL）。
//!
//! 使用 sqlx `Any` 驱动：同一套查询代码在两种后端运行，
//! 按 `DATABASE_URL` 的 scheme 选择连接与迁移目录
//! （`migrations/` = SQLite，`migrations_pg/` = PostgreSQL）。

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use dioxus_logger::tracing;
use sqlx::any::AnyPoolOptions;
use sqlx::AnyPool;
use tokio::sync::OnceCell;

use crate::config;
use crate::error::AppError;

/// 全局连接池类型（SQLite 或 PostgreSQL，由 DATABASE_URL 决定）。
pub type Db = AnyPool;

static POOL: LazyLock<OnceCell<Db>> = LazyLock::new(OnceCell::new);

/// Any 驱动注册（SQLite + PostgreSQL），进程内一次。
static DRIVERS: LazyLock<()> = LazyLock::new(sqlx::any::install_default_drivers);

/// 获取全局连接池，首次调用时创建、执行迁移并写入初始管理员。
pub async fn pool() -> Result<&'static Db, AppError> {
    POOL.get_or_try_init(init).await
}

/// 连接地址是否为 PostgreSQL。
fn is_postgres(url: &str) -> bool {
    url.starts_with("postgres://") || url.starts_with("postgresql://")
}

/// 迁移目录（按后端选择）。
fn migrations_dir(url: &str) -> PathBuf {
    let name = if is_postgres(url) {
        "migrations_pg"
    } else {
        "migrations"
    };
    // 优先当前工作目录（开发时从项目根启动）；部署时二进制可能位于
    // 其他目录，回退到编译期清单目录。
    let local = PathBuf::from(name);
    if local.is_dir() {
        return local;
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

async fn init() -> Result<Db, AppError> {
    let _ = &*DRIVERS;
    let cfg = config::current();
    ensure_parent_dir(&cfg.database_url)?;

    let pool = connect_pool(&cfg.database_url, 4).await?;
    run_migrations(&pool, &cfg.database_url).await?;

    // 初始管理员种子：失败只记录日志，不阻塞启动。
    match crate::application::auth::seed_admin(&pool).await {
        Ok(true) => tracing::info!("seeded initial admin user"),
        Ok(false) => {}
        Err(e) => tracing::warn!("admin seed skipped: {e:?}"),
    }

    Ok(pool)
}

/// 测试用：单连接内存数据库（所有连接共享同一个库）。
pub async fn in_memory_pool() -> Result<Db, AppError> {
    let _ = &*DRIVERS;
    let pool = connect_pool("sqlite::memory:", 1).await?;
    run_migrations(&pool, "sqlite::memory:").await?;
    Ok(pool)
}

/// 按连接地址创建连接池；SQLite 附加 WAL 与外键 pragma。
async fn connect_pool(url: &str, max_connections: u32) -> Result<Db, AppError> {
    let mut options = AnyPoolOptions::new();
    options = options.max_connections(max_connections);

    if !is_postgres(url) {
        // SQLite：外键默认关闭，逐连接开启；WAL 提升并发读写能力。
        options = options.after_connect(|conn, _meta| {
            Box::pin(async move {
                sqlx::query("PRAGMA foreign_keys = ON")
                    .execute(&mut *conn)
                    .await?;
                sqlx::query("PRAGMA journal_mode = WAL")
                    .execute(&mut *conn)
                    .await?;
                Ok(())
            })
        });
    }

    let pool = options.connect(url).await?;
    Ok(pool)
}

/// 执行对应后端的迁移。
async fn run_migrations(pool: &Db, url: &str) -> Result<(), AppError> {
    let dir = migrations_dir(url);
    let migrator = sqlx::migrate::Migrator::new(dir).await?;
    migrator.run(pool).await?;
    Ok(())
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

/// DateTime 编码为 TEXT（RFC3339），兼容 SQLite 与 PostgreSQL 的 Any 驱动。
pub fn ts_encode(value: &DateTime<Utc>) -> String {
    value.to_rfc3339()
}

/// TEXT（RFC3339）解码为 DateTime。
pub fn ts_decode(raw: &str) -> Result<DateTime<Utc>, AppError> {
    DateTime::parse_from_rfc3339(raw)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| AppError::Internal)
}

/// 将 SQL 中的 `?` 占位符按顺序改写为 `$1..$n`。
///
/// sqlx 的 Any 驱动不会为 PostgreSQL 重写占位符（SQLite 原生支持 `?`），
/// 统一使用 `$n`（SQLite 同样支持）保证两种数据库兼容。
pub fn normalize_placeholders(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut index = 0usize;
    for ch in sql.chars() {
        if ch == '?' {
            index += 1;
            out.push('$');
            out.push_str(&index.to_string());
        } else {
            out.push(ch);
        }
    }
    out
}
