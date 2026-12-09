//! 管理后台布局：顶栏 + 侧边导航 + 内容区。

use dioxus::prelude::*;

use crate::app::Route;

/// 管理后台布局。
#[component]
pub fn AdminLayout() -> Element {
    // 错误边界重试键：子树出错后重挂载以重试。
    let mut retry = use_signal(|| 0u32);
    rsx! {
        div { id: "admin-shell",
            header { id: "admin-header",
                div { class: "header-inner",
                    Link { to: Route::AdminDashboard {}, class: "brand", "Dioxus Blog 管理后台" }
                    div { class: "header-actions",
                        Link { to: Route::Home { page: None }, class: "nav-link", "返回站点" }
                    }
                }
            }
            div { class: "admin-body",
                nav { class: "admin-sidebar", "aria-label": "后台导航",
                    Link { to: Route::AdminDashboard {}, class: "admin-nav-link", "仪表盘" }
                    Link { to: Route::AdminArticles { page: None, status: None }.href(), class: "admin-nav-link", "文章" }
                    Link { to: Route::AdminComments { page: None }.href(), class: "admin-nav-link", "评论" }
                    Link { to: Route::AdminUsers { page: None }.href(), class: "admin-nav-link", "用户" }
                    Link { to: Route::AdminCategories {}, class: "admin-nav-link", "分类" }
                    Link { to: Route::AdminTags {}, class: "admin-nav-link", "标签" }
                    Link { to: Route::AdminImport {}, class: "admin-nav-link", "导入" }
                }
                main { class: "admin-main",
                    div { class: "container",
                        ErrorBoundary {
                            key: "{retry()}",
                            handle_error: move |_| rsx! {
                                div { class: "error-state", role: "alert",
                                    p { "页面加载失败，请重试。" }
                                    button {
                                        class: "btn",
                                        onclick: move |_| retry.with_mut(|v| *v += 1),
                                        "重试"
                                    }
                                }
                            },
                            Outlet::<Route> {}
                        }
                    }
                }
            }
        }
    }
}
