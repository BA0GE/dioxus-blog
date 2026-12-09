//! 注册页。

use dioxus::prelude::*;

use crate::api::{friendly_message, register_user};
use crate::app::Route;
use crate::components::session::bump_session_version;

/// 注册页。
#[component]
pub fn Register() -> Element {
    let navigator = use_navigator();
    let mut username = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut busy = use_signal(|| false);

    let error_block: Element = match error() {
        Some(message) => rsx! { p { class: "form-error", role: "alert", "{message}" } },
        None => rsx! {},
    };

    rsx! {
        section { class: "auth-card",
            h1 { "注册" }
            {error_block}
            form {
                onsubmit: move |evt| {
                    evt.prevent_default();
                    let username = username();
                    let email = email();
                    let password = password();
                    let confirm = confirm();
                    let navigator = navigator;
                    async move {
                        if password != confirm {
                            error.set(Some("两次输入的密码不一致".to_string()));
                            return;
                        }
                        busy.set(true);
                        error.set(None);
                        match register_user(username, email, password).await {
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
                    label { for: "register-username", "用户名" }
                    input {
                        id: "register-username",
                        value: username,
                        oninput: move |evt| username.set(evt.value()),
                        autocomplete: "username",
                        minlength: 3,
                        maxlength: 20,
                        required: true,
                    }
                    span { class: "form-hint", "3-20 位字母、数字、下划线或连字符" }
                }
                div { class: "form-field",
                    label { for: "register-email", "邮箱" }
                    input {
                        id: "register-email",
                        value: email,
                        oninput: move |evt| email.set(evt.value()),
                        r#type: "email",
                        autocomplete: "email",
                        required: true,
                    }
                }
                div { class: "form-field",
                    label { for: "register-password", "密码" }
                    input {
                        id: "register-password",
                        value: password,
                        oninput: move |evt| password.set(evt.value()),
                        r#type: "password",
                        autocomplete: "new-password",
                        minlength: 8,
                        maxlength: 72,
                        required: true,
                    }
                    span { class: "form-hint", "至少 8 位" }
                }
                div { class: "form-field",
                    label { for: "register-confirm", "确认密码" }
                    input {
                        id: "register-confirm",
                        value: confirm,
                        oninput: move |evt| confirm.set(evt.value()),
                        r#type: "password",
                        autocomplete: "new-password",
                        required: true,
                    }
                }
                button { class: "btn btn-primary", type: "submit", disabled: busy,
                    if busy() { "注册中…" } else { "注册" }
                }
            }
            p { class: "auth-switch",
                "已有账号？ "
                Link { to: Route::Login {}, "去登录" }
            }
        }
    }
}
