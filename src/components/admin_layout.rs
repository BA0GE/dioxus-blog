//! 管理后台布局：顶栏 + 侧边导航 + 内容区。

use dioxus::prelude::*;

use crate::app::Route;

/// 管理后台布局。
#[component]
pub fn AdminLayout() -> Element {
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
                    Link { to: Route::AdminArticles { page: None, status: None }, class: "admin-nav-link", "文章" }
                    Link { to: Route::AdminComments { page: None }, class: "admin-nav-link", "评论" }
                    Link { to: Route::AdminUsers { page: None }, class: "admin-nav-link", "用户" }
                    Link { to: Route::AdminCategories {}, class: "admin-nav-link", "分类" }
                    Link { to: Route::AdminTags {}, class: "admin-nav-link", "标签" }
                    Link { to: Route::AdminImport {}, class: "admin-nav-link", "导入" }
                }
                main { class: "admin-main",
                    div { class: "container",
                        Outlet::<Route> {}
                    }
                }
            }
        }
    }
}
