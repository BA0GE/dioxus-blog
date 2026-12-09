//! 认证基础设施测试：密码哈希与 Cookie 工具。

use dioxus_blog::infrastructure::auth::{
    expired_cookie, hash_password, new_session_token, parse_cookie, session_cookie, SESSION_TTL,
};

#[test]
fn hash_produces_phc_string_and_verifies() {
    let hash = hash_password("hunter42").unwrap();
    assert!(hash.starts_with("$argon2id$"));
    // PHC 字符串包含盐与哈希，不包含明文。
    assert!(!hash.contains("hunter42"));
}

#[test]
fn verify_password_matches_only_correct() {
    let hash = hash_password("correct horse").unwrap();
    assert!(dioxus_blog::infrastructure::auth::verify_password(
        "correct horse",
        &hash
    ));
    assert!(!dioxus_blog::infrastructure::auth::verify_password(
        "wrong horse",
        &hash
    ));
    // 损坏的哈希不 panic。
    assert!(!dioxus_blog::infrastructure::auth::verify_password(
        "x",
        "not-a-phc-string"
    ));
}

#[test]
fn hashes_are_salted_uniquely() {
    let a = hash_password("same").unwrap();
    let b = hash_password("same").unwrap();
    assert_ne!(a, b);
    assert!(dioxus_blog::infrastructure::auth::verify_password(
        "same", &a
    ));
    assert!(dioxus_blog::infrastructure::auth::verify_password(
        "same", &b
    ));
}

#[test]
fn session_tokens_are_unique_hex() {
    let tokens: Vec<String> = (0..100).map(|_| new_session_token()).collect();
    let unique: std::collections::HashSet<_> = tokens.iter().collect();
    assert_eq!(unique.len(), tokens.len());
    for token in &tokens {
        assert_eq!(token.len(), 32);
        assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
    }
}

#[test]
fn parse_cookie_reads_named_value() {
    let header = "other=1; blog_session=abc123; theme=dark";
    assert_eq!(
        parse_cookie(header, "blog_session").as_deref(),
        Some("abc123")
    );
    assert_eq!(parse_cookie(header, "missing"), None);
    assert_eq!(parse_cookie("", "blog_session"), None);
}

#[test]
fn session_cookie_contains_security_attributes() {
    let value = session_cookie("blog_session", "tok", SESSION_TTL);
    assert!(value.starts_with("blog_session=tok"));
    assert!(value.contains("HttpOnly"));
    assert!(value.contains("SameSite=Lax"));
    assert!(value.contains("Path=/"));

    let expired = expired_cookie("blog_session");
    assert!(expired.starts_with("blog_session="));
    assert!(expired.contains("Max-Age=0"));
}
