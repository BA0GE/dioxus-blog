//! 登录页。

use dioxus::prelude::*;

use crate::api::{friendly_message, login_user, oauth_enabled, suspend_value};
use crate::app::Route;
use crate::components::session::bump_session_version;

/// 登录页。
#[component]
pub fn Login() -> Element {
    let navigator = use_navigator();
    let mut identifier = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut busy = use_signal(|| false);

    // GitHub OAuth 入口（配置了凭证才显示）。
    let oauth_resource = use_server_future(oauth_enabled)?;
    let oauth_on: bool = suspend_value(&oauth_resource)?;
    let oauth_block: Element = if oauth_on {
        rsx! {
            div { class: "auth-divider", "或" }
            a { class: "btn oauth-github", href: "/auth/github", "GitHub 登录" }
        }
    } else {
        rsx! {}
    };

    let error_block: Element = match error() {
        Some(message) => rsx! { p { class: "form-error", role: "alert", "{message}" } },
        None => rsx! {},
    };

    rsx! {
        section { class: "auth-card",
            h1 { "登录" }
            {error_block}
            form {
                onsubmit: move |evt| {
                    evt.prevent_default();
                    let identifier = identifier();
                    let password = password();
                    let navigator = navigator;
                    async move {
                        busy.set(true);
                        error.set(None);
                        match login_user(identifier, password).await {
                            Ok(_) => {
                                bump_session_version();
                                navigator.push(Route::Home { page: None });
                            }
                            Err(err) => error.set(Some(friendly_message(&err))),
                        }
                        busy.set(false);
                    }
                },
                div { class: "form-field",
                    label { for: "login-identifier", "用户名或邮箱" }
                    input {
                        id: "login-identifier",
                        value: identifier,
                        oninput: move |evt| identifier.set(evt.value()),
                        autocomplete: "username",
                        required: true,
                    }
                }
                div { class: "form-field",
                    label { for: "login-password", "密码" }
                    input {
                        id: "login-password",
                        value: password,
                        oninput: move |evt| password.set(evt.value()),
                        r#type: "password",
                        autocomplete: "current-password",
                        required: true,
                    }
                }
                button { class: "btn btn-primary", type: "submit", disabled: busy,
                    if busy() { "登录中…" } else { "登录" }
                }
            }
            {oauth_block}
            p { class: "auth-switch",
                "还没有账号？ "
                Link { to: Route::Register {}, "立即注册" }
            }
        }
    }
}
