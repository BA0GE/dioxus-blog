//! 用户个人主页：公开资料展示 + 本人编辑。

use dioxus::prelude::*;

use crate::api::{
    friendly_message, get_current_user, get_user_profile, suspend_resource, update_avatar,
    update_profile,
};
use crate::components::session::{bump_session_version, SESSION_VERSION};
use crate::domain::user::{UserDto, UserPublic};

/// 个人主页。
#[component]
pub fn Profile(username: String) -> Element {
    // 路由参数变化时重挂载（use_server_future 只对信号响应）。
    let key = username.clone();
    rsx! {
        // 单元素列表包裹：key 变化时重挂载
        // （use_server_future 只对信号响应，且 key 仅在列表 diff 中生效）。
        for _ in 0..1 {
            ProfilePage { key: "{key}", username: username.clone() }
        }
    }
}

/// 个人主页主体。
#[component]
fn ProfilePage(username: String) -> Element {
    // 公开资料。
    let profile = use_server_future({
        let username_for_fetch = username.clone();
        move || {
            let _version = SESSION_VERSION();
            get_user_profile(username_for_fetch.clone())
        }
    })?;

    // 当前访问者（判断是否本人）。
    let viewer = use_server_future(move || {
        let _version = SESSION_VERSION();
        get_current_user()
    })?;

    // None = 加载中；Some(None) = 不存在；Some(Some(...)) = 已加载。
    let profile_data: Option<Option<UserPublic>> = suspend_resource(&profile)?;
    let viewer_data: Option<Option<UserDto>> = suspend_resource(&viewer)?;

    let is_self = match (&profile_data, &viewer_data) {
        (Some(Some(profile)), Some(Some(viewer))) => profile.username == viewer.username,
        _ => false,
    };

    let body: Element = match profile_data {
        None => rsx! { p { class: "empty-state", "加载中…" } },
        Some(None) => rsx! { p { class: "empty-state", "用户 {username} 不存在" } },
        Some(Some(profile)) => {
            let avatar: Element = match &profile.avatar_path {
                Some(path) => rsx! {
                    img { class: "avatar avatar-img", src: "{path}", alt: "{profile.display_name}" }
                },
                None => rsx! {
                    div { class: "avatar", aria_hidden: "true",
                        "{profile.display_name.chars().next().unwrap_or('?')}"
                    }
                },
            };
            let edit_form: Element = if is_self {
                rsx! { EditProfileForm {
                    display_name: profile.display_name.clone(),
                    bio: profile.bio.clone(),
                    avatar_path: profile.avatar_path.clone(),
                } }
            } else {
                rsx! {}
            };
            rsx! {
                div { class: "profile-card",
                    {avatar}
                    h1 { "{profile.display_name}" }
                    p { class: "profile-username", "@{profile.username}" }
                    if profile.bio.is_empty() {
                        p { class: "profile-bio profile-bio-empty", "这个人很懒，什么都没有写。" }
                    } else {
                        p { class: "profile-bio", "{profile.bio}" }
                    }
                    p { class: "profile-joined",
                        "注册于 {profile.created_at.format(\"%Y 年 %m 月 %d 日\")}"
                    }
                    {edit_form}
                }
            }
        }
    };

    rsx! {
        section { class: "profile-page",
            {body}
        }
    }
}

/// 资料编辑表单（仅本人可见）。
#[component]
fn EditProfileForm(display_name: String, bio: String, avatar_path: Option<String>) -> Element {
    let mut name = use_signal(move || display_name);
    let mut bio_input = use_signal(move || bio);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut busy = use_signal(|| false);
    let mut saved = use_signal(|| false);

    // 当前头像预览。
    let current_avatar: Element = match avatar_path {
        Some(path) => rsx! {
            img { class: "avatar avatar-sm", src: "{path}", alt: "当前头像" }
        },
        None => rsx! {},
    };

    let status_block: Element = match (error(), saved()) {
        (Some(message), _) => rsx! { p { class: "form-error", role: "alert", "{message}" } },
        (None, true) => rsx! { p { class: "form-success", role: "status", "资料已保存" } },
        (None, false) => rsx! {},
    };

    rsx! {
        form { class: "profile-edit",
            onsubmit: move |evt| {
                evt.prevent_default();
                let name = name();
                let bio = bio_input();
                async move {
                    busy.set(true);
                    error.set(None);
                    saved.set(false);
                    match update_profile(name, bio).await {
                        Ok(_) => {
                            bump_session_version();
                            saved.set(true);
                        }
                        Err(err) => error.set(Some(friendly_message(&err))),
                    }
                    busy.set(false);
                }
            },
            h2 { "编辑资料" }
            {status_block}
            div { class: "form-field",
                label { for: "profile-avatar", "头像" }
                {current_avatar}
                input {
                    id: "profile-avatar",
                    name: "avatar",
                    r#type: "file",
                    accept: "image/png,image/jpeg,image/gif,image/webp,image/avif",
                    onchange: move |evt| {
                        async move {
                            let file = match evt.data().get_first("avatar") {
                                Some(FormValue::File(Some(file))) => file,
                                _ => return,
                            };
                            let name = file.name();
                            match file.read_bytes().await {
                                Ok(bytes) => match update_avatar(name, bytes.to_vec()).await {
                                    Ok(_) => {
                                        saved.set(true);
                                        bump_session_version();
                                    }
                                    Err(err) => error.set(Some(friendly_message(&err))),
                                },
                                Err(_) => error.set(Some("头像读取失败".to_string())),
                            }
                        }
                    },
                }
                span { class: "form-hint", "选择图片后自动上传（最大 2 MB）" }
            }
            div { class: "form-field",
                label { for: "profile-display-name", "昵称" }
                input {
                    id: "profile-display-name",
                    value: name,
                    oninput: move |evt| name.set(evt.value()),
                    maxlength: 50,
                    required: true,
                }
            }
            div { class: "form-field",
                label { for: "profile-bio-input", "简介" }
                textarea {
                    id: "profile-bio-input",
                    value: bio_input,
                    oninput: move |evt| bio_input.set(evt.value()),
                    rows: 4,
                    maxlength: 280,
                }
            }
            button { class: "btn btn-primary", type: "submit", disabled: busy,
                if busy() { "保存中…" } else { "保存" }
            }
        }
    }
}
