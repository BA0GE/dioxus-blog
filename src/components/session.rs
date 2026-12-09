//! 会话相关的全局状态。

use dioxus::prelude::*;

/// 会话版本号：登录/退出/资料更新后递增。
///
/// 依赖它的 `use_server_future` 会重新拉取数据（如导航栏用户信息）。
pub static SESSION_VERSION: GlobalSignal<u32> = GlobalSignal::new(|| 0);

/// 递增会话版本号。
pub fn bump_session_version() {
    SESSION_VERSION.with_mut(|version| *version += 1);
}
