# PROJECT_STATUS.md — 项目开发状态

## 1. 项目基本信息

| 项目 | 内容 |
|---|---|
| 项目名称 | Dioxus Blog |
| 开发语言 | Rust |
| UI 框架 | Dioxus 0.7（fullstack + router） |
| 应用方向 | 个人博客系统 |
| 目标平台 | Web |
| 数据库 | SQLite（sqlx 0.9，WAL 模式） |
| 部署方式 | 本地运行、Linux 服务器部署 |
| 当前阶段 | P2 用户系统与认证（开发中） |
| 需求状态 | 已确认 |
| 业务开发状态 | 进行中 |

## 2. 当前阶段

- [x] 需求分析
- [x] 技术方案确认
- [x] 项目文档初始化
- [x] 项目代码初始化（P1）
- [ ] 核心功能开发（P2-P4）
- [ ] 测试与修复（持续）
- [ ] 文档完善
- [ ] 发布准备

## 3. 开发计划（MVP 五阶段）

| 阶段 | 目标 | 状态 |
|---|---|---|
| P1 基础架构 | 项目骨架、配置、错误、DB 连接与迁移、路由与布局、CSS 基础 | ✅ 完成 |
| P2 用户与认证 | users/sessions、Argon2、注册/登录/退出、Cookie Session、权限校验、个人主页、管理员种子 | ✅ 完成（冒烟验证通过） |
| P3 文章与分类标签 | 文章 CRUD、草稿/发布、Markdown 渲染与代码高亮、首页分页、文章详情、分类/标签页、后台文章管理 | ⬜ 待开始 |
| P4 交互与导入 | 评论、点赞、搜索、Markdown 导入、封面/头像上传 | ⬜ 待开始 |
| P5 收尾 | 响应式完善、空态/错误态、无障碍、README、Linux 部署、全量验收 | ⬜ 待开始 |

依赖关系：P1 → P2 → P3 → P4 → P5。

## 4. 已完成

### P1 基础架构

- [x] Git 仓库初始化（main 分支）。
- [x] Cargo.toml：dioxus 0.7（router + fullstack）、sqlx 0.9（sqlite/chrono/uuid/migrate/macros）、argon2 0.6、comrak 1.3（syntect 高亮）、ammonia 4、cookie 0.18、dotenvy、uuid、chrono、thiserror。
- [x] 平台特性分离：`web`（客户端）/ `server`（服务端），`dx serve` 驱动。
- [x] 原生/WASM 依赖按 `target_arch` 分离。
- [x] Dioxus.toml（fullstack 平台配置）。
- [x] `config` 模块：环境变量配置（DATABASE_URL、UPLOAD_DIR、ADMIN_*、SESSION_COOKIE_NAME）+ 默认值。
- [x] `error` 模块：AppError（NotFound/Unauthorized/Forbidden/Validation/Conflict/Db/Migration/Io/Internal）+ 状态码映射。
- [x] `infrastructure::db`：SQLite 连接池（WAL、外键、create_if_missing）+ sqlx 迁移 + 测试内存池。
- [x] 路由与布局：AppShell（页头导航/内容区/页脚）、首页占位、CSS 设计变量与基础样式。
- [x] 应用入口：main.rs（dotenv + 日志 + launch）。

### P2 用户系统与认证

- [x] 迁移 0001_users、0002_sessions（含 CHECK 约束与索引）。
- [x] `domain::user`：User/UserDto/UserPublic/Role + 校验规则（用户名/邮箱/密码/昵称/简介）。
- [x] `infrastructure::auth`：Argon2id 哈希与校验、UUID Session Token、Cookie 解析与 Set-Cookie 构建（HttpOnly + SameSite=Lax + Path=/）。
- [x] `application::user`：用户行记录与 CRUD（参数化查询）。
- [x] `application::auth`：注册（含自动登录）、登录、退出、Session 创建/清理/过期、当前用户、require_user/require_admin、资料更新、管理员种子。
- [x] `api` 模块：Server Functions（register/login/logout/get_current_user/update_profile/get_user_profile）+ AppError→ServerFnError 转换 + 用户友好错误消息。
- [x] 页面：登录、注册、个人主页（公开资料 + 本人编辑）、管理仪表盘占位（含权限检查）。
- [x] 导航栏：SSR 加载当前用户、登录/注册入口、用户菜单（个人主页/管理后台/退出）。
- [x] 会话版本全局信号：登录/退出后触发导航重新加载。
- [x] 管理员种子：用户表为空且配置 ADMIN_USERNAME/ADMIN_PASSWORD 时自动创建。

### 提前完成（P3 内容）

- [x] `infrastructure::markdown`：comrak 渲染（GFM 扩展）+ syntect 代码高亮（base16-ocean.dark 内联样式）+ ammonia 清洗（防 XSS）。

## 5. 正在进行

- P2 冒烟验证已完成（dx serve + curl 全链路），下一步进入 P3。

## 5.1 P2 冒烟验证结果（2026-12-09）

- `dx serve` 启动成功，SSR 首页 200。
- 管理员种子：首次启动自动创建 admin（ADMIN_USERNAME/ADMIN_PASSWORD）。
- 注册：`POST /api/register_user` 创建用户并写入 Session。
- 登录：`POST /api/login_user` 返回用户并设置 HttpOnly Cookie（SameSite=Lax）。
- 导航栏 SSR：访客显示「登录/注册」；管理员显示「管理后台/个人主页/退出」。
- 个人主页 `/u/admin`：公开资料 + 本人「编辑资料」表单。
- `/admin`：管理员看到仪表盘占位；访客看到「请先登录」。
- 退出：删除 Session 记录并下发 `Max-Age=0` Cookie。
- SQLite：WAL 模式生效，users/sessions 表与迁移记录正常。

## 6. 待办事项

### P3：文章与分类标签

- [ ] categories/tags/article_tags/articles 迁移。
- [ ] 文章领域模型与校验（标题/摘要/状态/Slug）。
- [ ] 文章 CRUD + 发布/草稿（服务端权限校验）。
- [ ] 首页文章列表 + 分页（仅已发布、时间倒序）。
- [ ] 文章详情页（Markdown 渲染、代码高亮、分类标签、分享 URL）。
- [ ] 分类页/标签页。
- [ ] 后台文章管理（列表/新建/编辑/删除确认）。
- [ ] Markdown 编辑器 + 实时预览。

### P4：交互与导入

- [ ] 评论（发表/删除自己的/管理员删除任意）。
- [ ] 点赞（切换/计数/状态）。
- [ ] 搜索页（标题+正文，仅已发布）。
- [ ] Markdown 文件导入（YAML Front Matter → 草稿，不覆盖）。
- [ ] 封面/头像上传（类型与大小校验、路径安全）。

### P5：完善与发布

- [ ] 响应式与空态/错误态完善。
- [ ] 无障碍属性检查。
- [ ] README 完善（运行、配置、部署）。
- [ ] Linux 部署验证（release 构建 + 静态资源）。
- [ ] 数据备份说明（数据库 + 上传目录）。
- [ ] PRD 验收清单逐项核对。

## 7. 已知问题

1. 导航栏用户信息在每个页面 SSR 时都会查询一次（MVP 可接受，后续可加缓存）。
2. 服务端函数错误在 UI 上统一显示为 `message` 字段，无重试机制。
3. `dx` 命令在本机被 homebrew 的 deno dx 遮蔽，需使用 `~/.cargo/bin/dx`。
4. ~~dioxus-cli 0.7.11 + dioxus 0.7.10 版本不匹配警告~~：已安装 dioxus-cli 0.7.10 对齐
   （需要 `OPENSSL_DIR=/opt/homebrew/opt/openssl` 才能构建）。

## 8. 技术决策

### 8.1 Rust + Dioxus

使用 Rust + Dioxus 0.7 fullstack。单 crate，`web`/`server` 特性分离，
`target_arch` 区分原生与 WASM 依赖。

### 8.2 模块化单体

domain（模型与规则）/ application（用例）/ infrastructure（DB、认证、Markdown）/
api（Server Functions）/ pages + components（UI）。UI 不承载业务逻辑。

### 8.3 SQLite

WAL 模式、外键开启、最多 4 连接。迁移用 sqlx migrate（版本化 SQL 文件）。

### 8.4 认证方案

Argon2id 密码哈希 + 数据库 Session + HttpOnly Cookie（SameSite=Lax 作基础 CSRF 防护）。
权限在服务端校验（require_user / require_admin）。

### 8.5 Markdown 方案

comrak（GFM 扩展）+ syntect 代码高亮（内联样式主题）+ ammonia 白名单清洗。
原始 HTML 放行后统一消毒，防 XSS。

### 8.6 文件存储

MVP 使用本地文件系统（UPLOAD_DIR），上传校验在 P4 实现。

### 8.7 数据加载

页面数据使用 `use_server_future`（SSR 期间执行并水合）；
登录态通过全局 SESSION_VERSION 信号驱动刷新。

## 9. 最近更新

### 2026-12-09（二）

完成 P1 基础架构与 P2 用户系统认证开发。

验证结果：

- `cargo check --all-targets`：通过（0 警告）。
- `cargo check --features server`：通过。
- `cargo check --target wasm32-unknown-unknown --features web`：通过。
- `cargo clippy --all-targets`（含 server 特性）：通过（0 警告）。
- `cargo fmt --all -- --check`：通过。
- `cargo test`：26 个测试全部通过（配置 2、用户校验 6、认证基础设施 6、
  用户存储与会话 6、Markdown 渲染 6）。

### 2026-12-09（一）

完成需求分析与技术方案确认，生成四份初始化文档。

## 10. 项目协作规则

后续 AI 接手项目时必须：

1. 阅读 AGENTS.md。
2. 阅读 PROJECT_STATUS.md。
3. 阅读 PRD.md。
4. 阅读 README.md。
5. 检查实际代码。
6. 检查 Git 状态。
7. 根据真实进度继续开发。

不得根据聊天记录推测项目已经完成的功能。

不得把待办事项描述为已经实现。

不得擅自修改已经确认的产品需求。

---

**当前状态：P1/P2 完成并通过冒烟验证，下一步 P3（文章与分类标签）。**