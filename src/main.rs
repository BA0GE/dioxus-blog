//! 应用入口。
//!
//! 本地开发：`dx serve`
//! 服务端运行：`cargo run --features server`

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        dotenvy::dotenv().ok();
        dioxus_logger::init(dioxus_logger::tracing::Level::INFO).expect("failed to init logger");
    }
    dioxus::launch(dioxus_blog::app::App);
}
