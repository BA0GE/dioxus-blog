//! 管理后台页面。

pub mod articles;
pub mod dashboard;
pub mod editor;
pub mod import;
pub mod terms;

pub use articles::AdminArticles;
pub use dashboard::AdminDashboard;
pub use editor::{AdminArticleEdit, AdminArticleNew};
pub use import::AdminImport;
pub use terms::{AdminCategories, AdminTags};
