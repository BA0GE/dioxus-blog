//! 路由链接地址测试。

use dioxus_blog::app::Route;

#[test]
fn route_href_strips_trailing_question_mark() {
    // 空 query 参数不留尾部 `?`。
    assert_eq!(Route::Home { page: None }.href(), "/");
    assert_eq!(
        Route::AdminArticles {
            page: None,
            status: None
        }
        .href(),
        "/admin/articles"
    );
    assert_eq!(
        Route::AdminComments { page: None }.href(),
        "/admin/comments"
    );
    assert_eq!(Route::AdminUsers { page: None }.href(), "/admin/users");
    assert_eq!(
        Route::Search {
            q: None,
            page: None
        }
        .href(),
        "/search"
    );
    assert_eq!(
        Route::Category {
            slug: "rust".to_string(),
            page: None
        }
        .href(),
        "/category/rust"
    );

    // 带参数时正常保留（无尾部分隔符）。
    assert_eq!(Route::Home { page: Some(2) }.href(), "/?page=2");
    assert_eq!(
        Route::Search {
            q: Some("rust".to_string()),
            page: None
        }
        .href(),
        "/search?q=rust"
    );
}
