//! 分类与标签领域测试。

use dioxus_blog::domain::taxonomy::{generate_slug, validate_term_name};
use dioxus_blog::error::AppError;

#[test]
fn slug_generation_basic() {
    assert_eq!(generate_slug("Rust Tips"), "rust-tips");
    assert_eq!(generate_slug("  Hello   World  "), "hello-world");
    assert_eq!(generate_slug("C++ & Rust"), "c-rust");
    assert_eq!(generate_slug("a--b"), "a-b");
}

#[test]
fn slug_generation_unicode() {
    // Unicode 字母数字保留。
    assert_eq!(generate_slug("技术"), "技术");
    assert_eq!(generate_slug("Rust 入门"), "rust-入门");
    // 纯符号回退为原始名称。
    assert_eq!(generate_slug("---"), "---");
}

#[test]
fn term_name_validation() {
    assert_eq!(validate_term_name(" 技术 ").unwrap(), "技术");
    assert!(validate_term_name("").is_err());
    assert!(validate_term_name(&"字".repeat(41)).is_err());
    assert!(matches!(
        validate_term_name(""),
        Err(AppError::Validation(_))
    ));
}

#[tokio::test]
async fn create_category_unique_slug() {
    let pool = dioxus_blog::infrastructure::db::in_memory_pool()
        .await
        .unwrap();

    let first = dioxus_blog::application::taxonomy::create_category(&pool, "Rust")
        .await
        .unwrap();
    assert_eq!(first.slug, "rust");

    // 同名分类 => Conflict。
    let dup = dioxus_blog::application::taxonomy::create_category(&pool, "Rust")
        .await
        .unwrap_err();
    assert!(matches!(dup, AppError::Conflict(_)));

    // 不同名称但 slug 冲突（"Rust!" 也生成 rust）=> 自动加序号。
    let second = dioxus_blog::application::taxonomy::create_category(&pool, "Rust!")
        .await
        .unwrap();
    assert_eq!(second.slug, "rust-2");

    let list = dioxus_blog::application::taxonomy::list_categories(&pool)
        .await
        .unwrap();
    assert_eq!(list.len(), 2);
}

#[tokio::test]
async fn resolve_tags_reuses_and_creates() {
    let pool = dioxus_blog::infrastructure::db::in_memory_pool()
        .await
        .unwrap();

    let names = vec![
        "Rust".to_string(),
        "rust".to_string(),    // 精确匹配（大小写敏感）=> 新建
        String::new(),         // 跳过
        "  Rust ".to_string(), // trim 后与第一个重复 => 跳过
    ];
    let tags = dioxus_blog::application::taxonomy::resolve_tags(&pool, &names)
        .await
        .unwrap();
    assert_eq!(tags.len(), 2);

    // 再次解析已有标签 => 不重复创建。
    let again = dioxus_blog::application::taxonomy::resolve_tags(&pool, &["Rust".to_string()])
        .await
        .unwrap();
    assert_eq!(again.len(), 1);
    assert_eq!(
        dioxus_blog::application::taxonomy::count_tags(&pool)
            .await
            .unwrap(),
        2
    );
}

#[tokio::test]
async fn delete_category_and_tag() {
    let pool = dioxus_blog::infrastructure::db::in_memory_pool()
        .await
        .unwrap();

    let category = dioxus_blog::application::taxonomy::create_category(&pool, "A")
        .await
        .unwrap();
    let tag = dioxus_blog::application::taxonomy::create_tag(&pool, "T")
        .await
        .unwrap();

    dioxus_blog::application::taxonomy::delete_category(&pool, category.id)
        .await
        .unwrap();
    dioxus_blog::application::taxonomy::delete_tag(&pool, tag.id)
        .await
        .unwrap();

    assert_eq!(
        dioxus_blog::application::taxonomy::count_categories(&pool)
            .await
            .unwrap(),
        0
    );

    // 删除不存在的 => NotFound。
    let err = dioxus_blog::application::taxonomy::delete_category(&pool, 999)
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::NotFound(_)));
}
