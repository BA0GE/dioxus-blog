//! 应用入口。
//!
//! 本地开发：`dx serve`
//! 服务端运行：`cargo run --features server`

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        dotenvy::dotenv().ok();
        dioxus_logger::init(dioxus_logger::tracing::Level::INFO).expect("failed to init logger");
        // 预建上传目录：dioxus 静态路由在服务启动时枚举 public/ 下的目录，
        // 目录必须在此之前存在，/uploads/... 才能被服务。
        let _ = std::fs::create_dir_all(dioxus_blog::infrastructure::storage::upload_dir());
    }
    dioxus::launch(dioxus_blog::app::App);
}
