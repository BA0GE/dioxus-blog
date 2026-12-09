//! 用户领域校验规则测试。

use dioxus_blog::domain::user::{
    validate_bio, validate_display_name, validate_email, validate_password, validate_username, Role,
};
use dioxus_blog::error::AppError;

#[test]
fn username_accepts_valid() {
    assert_eq!(validate_username("alice").unwrap(), "alice");
    assert_eq!(validate_username(" alice_1-x ").unwrap(), "alice_1-x");
    assert_eq!(validate_username("abc").unwrap(), "abc");
    // 20 位上限
    let long = "a".repeat(20);
    assert_eq!(validate_username(&long).unwrap(), long);
}

#[test]
fn username_rejects_invalid() {
    assert!(matches!(
        validate_username("ab"),
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        validate_username("a".repeat(21).as_str()),
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        validate_username("has space"),
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        validate_username("中文名字"),
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        validate_username(""),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn email_normalizes_and_validates() {
    assert_eq!(
        validate_email(" Alice@Example.COM ").unwrap(),
        "alice@example.com"
    );
    assert!(matches!(
        validate_email("no-at-sign"),
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        validate_email("@nodomain.com"),
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        validate_email("user@nodot"),
        Err(AppError::Validation(_))
    ));
    assert!(matches!(validate_email(""), Err(AppError::Validation(_))));
}

#[test]
fn password_length_rules() {
    assert!(validate_password("12345678").is_ok());
    assert!(matches!(
        validate_password("1234567"),
        Err(AppError::Validation(_))
    ));
    assert!(validate_password(&"a".repeat(72)).is_ok());
    assert!(matches!(
        validate_password(&"a".repeat(73)),
        Err(AppError::Validation(_))
    ));
    // 密码不做 trim，原样保留。
    assert_eq!(validate_password(" pw12345 ").unwrap(), " pw12345 ");
}

#[test]
fn display_name_and_bio_rules() {
    assert_eq!(validate_display_name(" 昵称 ").unwrap(), "昵称");
    assert!(matches!(
        validate_display_name(""),
        Err(AppError::Validation(_))
    ));
    assert!(validate_bio("").is_ok());
    assert!(validate_bio(&"字".repeat(280)).is_ok());
    assert!(matches!(
        validate_bio(&"字".repeat(281)),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn role_serialization() {
    assert_eq!(Role::Admin.as_str(), "admin");
    assert_eq!(Role::User.as_str(), "user");
    assert_eq!(Role::parse("admin"), Some(Role::Admin));
    assert_eq!(Role::parse("user"), Some(Role::User));
    assert_eq!(Role::parse("root"), None);
    assert!(Role::Admin.is_admin());
    assert!(!Role::User.is_admin());
}
