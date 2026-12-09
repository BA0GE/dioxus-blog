//! 应用根组件与路由定义。

// dioxus-router 的 Routable derive 生成代码中含 `unreachable!()`，会产生噪音警告。
#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::components::admin_layout::AdminLayout;
use crate::components::layout::AppShell;
use crate::pages::admin::{
    AdminArticleEdit, AdminArticleNew, AdminArticles, AdminCategories, AdminComments,
    AdminDashboard, AdminImport, AdminTags, AdminUsers, MyArticleEdit, MyArticleNew,
};
use crate::pages::article::Article;
use crate::pages::category::Category;
use crate::pages::home::Home;
use crate::pages::login::Login;
use crate::pages::my_articles::MyArticles;
use crate::pages::profile::Profile;
use crate::pages::register::Register;
use crate::pages::search::Search;
use crate::pages::tag::Tag;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styles/main.css");

/// 全局路由。
#[derive(Clone, Routable, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppShell)]
    #[route("/?:page")]
    Home { page: Option<u32> },

    #[route("/login")]
    Login {},

    #[route("/register")]
    Register {},

    #[route("/u/:username")]
    Profile { username: String },

    #[route("/post/:id")]
    Article { id: i64 },

    #[route("/my/articles?:page")]
    MyArticles { page: Option<u32> },

    #[route("/my/articles/new")]
    MyArticleNew {},

    #[route("/my/articles/:id/edit")]
    MyArticleEdit { id: i64 },

    #[route("/category/:slug?:page")]
    Category { slug: String, page: Option<u32> },

    #[route("/tag/:slug?:page")]
    Tag { slug: String, page: Option<u32> },

    #[route("/search?:q&:page")]
    Search { q: Option<String>, page: Option<u32> },

    #[layout(AdminLayout)]
    #[route("/admin")]
    AdminDashboard {},

    #[route("/admin/articles?:page&:status")]
    AdminArticles { page: Option<u32>, status: Option<String> },

    #[route("/admin/articles/new")]
    AdminArticleNew {},

    #[route("/admin/articles/:id/edit")]
    AdminArticleEdit { id: i64 },

    #[route("/admin/categories")]
    AdminCategories {},

    #[route("/admin/tags")]
    AdminTags {},

    #[route("/admin/import")]
    AdminImport {},

    #[route("/admin/comments?:page")]
    AdminComments { page: Option<u32> },

    #[route("/admin/users?:page")]
    AdminUsers { page: Option<u32> },
}

/// 应用根组件。
#[component]
pub fn App() -> Element {
    rsx! {
        document::Title { "Dioxus Blog" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1" }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "alternate", r#type: "application/rss+xml", href: "/rss.xml", title: "Dioxus Blog RSS" }
        // 首屏前应用主题（localStorage / 系统偏好），避免闪烁。
        document::Script {
            {crate::components::theme::INIT_SCRIPT}
        }
        Router::<Route> {}
    }
}

/// 解码 percent-encoded 的路径段（如分类/标签 slug）。
///
/// dioxus-router 匹配路由时不会自动解码路径段，需要手动处理。
/// 对已解码的值是幂等的。
pub fn decode_path_segment(segment: &str) -> String {
    use dioxus_router::exports::percent_encoding::percent_decode_str;
    percent_decode_str(segment)
        .decode_utf8()
        .map(|decoded| decoded.into_owned())
        .unwrap_or_else(|_| segment.to_string())
}

impl Route {
    /// 清理后的链接地址。
    ///
    /// dioxus-router 的 Display 会为空的 query 参数留下尾部 `?` 或 `&`
    /// （如 `/?`、`/category/x?`、`/search?q=a&`），这里去除以便链接更干净。
    pub fn href(&self) -> String {
        self.to_string().trim_end_matches(['?', '&']).to_string()
    }
}

// rebuild trigger
