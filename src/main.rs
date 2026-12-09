//! 应用入口。
//!
//! 本地开发：`dx serve`（启用 server 特性）
//! 服务端运行：`cargo run --features server`
//!
//! 启用 server 特性时，服务端使用自定义 axum 路由：在 dioxus 应用之外追加
//! `/rss.xml`（RSS feed）与 `/uploads/{key}`（上传文件，逐请求读盘，
//! 启动后新上传立即可见）。其余平台回退到 `dioxus::launch`。

#[cfg(all(not(target_arch = "wasm32"), feature = "server"))]
fn main() {
    dotenvy::dotenv().ok();
    dioxus_logger::init(dioxus_logger::tracing::Level::INFO).expect("failed to init logger");
    // 预建上传目录（public/uploads）。
    let _ = std::fs::create_dir_all(dioxus_blog::infrastructure::storage::upload_dir());

    use dioxus::server::{axum, DioxusRouterExt, ServeConfig};

    dioxus::server::serve(|| async move {
        Ok(axum::Router::new()
            .route(
                "/rss.xml",
                axum::routing::get(dioxus_blog::api::rss_feed_handler),
            )
            .route(
                "/uploads/{key}",
                axum::routing::get(dioxus_blog::infrastructure::storage::upload_route_handler),
            )
            .route(
                "/auth/github",
                axum::routing::get(dioxus_blog::api::github_login),
            )
            .route(
                "/auth/github/callback",
                axum::routing::get(dioxus_blog::api::github_callback),
            )
            .serve_dioxus_application(ServeConfig::default(), dioxus_blog::app::App))
    });
}

#[cfg(not(all(not(target_arch = "wasm32"), feature = "server")))]
fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        dotenvy::dotenv().ok();
        dioxus_logger::init(dioxus_logger::tracing::Level::INFO).expect("failed to init logger");
    }
    dioxus::launch(dioxus_blog::app::App);
}
