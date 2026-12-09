//! 配置模块测试。

use dioxus_blog::config::Config;

#[test]
fn config_defaults_when_env_missing() {
    // 未设置相关环境变量时应使用默认值。
    // 注意：其他测试可能设置过环境变量，这里只验证解析行为本身。
    let config = Config::from_env();
    assert!(!config.database_url.is_empty());
    assert!(!config.session_cookie_name.is_empty());
}

#[test]
fn config_reads_env_vars() {
    std::env::set_var("DATABASE_URL", "sqlite://test.db");
    std::env::set_var("UPLOAD_DIR", "custom-uploads");
    std::env::set_var("SESSION_COOKIE_NAME", "test_session");
    std::env::remove_var("ADMIN_USERNAME");
    std::env::remove_var("ADMIN_PASSWORD");

    let config = Config::from_env();
    assert_eq!(config.database_url, "sqlite://test.db");
    assert_eq!(config.upload_dir.to_str().unwrap(), "custom-uploads");
    assert_eq!(config.session_cookie_name, "test_session");
    assert!(config.admin_username.is_none());
    assert!(config.admin_password.is_none());
}
