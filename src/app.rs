//! 应用根组件与路由定义。

// dioxus-router 的 Routable derive 生成代码中含 `unreachable!()`，会产生噪音警告。
#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::components::layout::AppShell;
use crate::pages::admin::AdminDashboard;
use crate::pages::home::Home;
use crate::pages::login::Login;
use crate::pages::profile::Profile;
use crate::pages::register::Register;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styles/main.css");

/// 全局路由。
#[derive(Clone, Routable, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppShell)]
    #[route("/")]
    Home {},

    #[route("/login")]
    Login {},

    #[route("/register")]
    Register {},

    #[route("/u/:username")]
    Profile { username: String },

    #[route("/admin")]
    AdminDashboard {},
}

/// 应用根组件。
#[component]
pub fn App() -> Element {
    rsx! {
        document::Title { "Dioxus Blog" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1" }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        Router::<Route> {}
    }
}
