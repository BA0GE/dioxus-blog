# PROJECT_STATUS.md — 项目开发状态

## 1. 项目基本信息

| 项目 | 内容 |
|---|---|
| 项目名称 | Dioxus Blog |
| 开发语言 | Rust |
| UI 框架 | Dioxus 0.7（fullstack + router） |
| 应用方向 | 个人博客系统 |
| 目标平台 | Web |
| 数据库 | SQLite / PostgreSQL（sqlx 0.9 AnyPool，SQLite WAL 模式） |
| 部署方式 | 本地运行、Linux 服务器部署 |
| 当前阶段 | MVP + P6（两轮）+ Linux 部署实测完成 |
| 需求状态 | 已确认 |
| 业务开发状态 | 进行中 |

## 2. 当前阶段

- [x] 需求分析
- [x] 技术方案确认
- [x] 项目文档初始化
- [x] 项目代码初始化（P1）
- [x] 核心功能开发（P2-P4）
- [x] 测试与修复（持续）
- [x] 文档完善
- [x] 发布准备

## 3. 开发计划（MVP 五阶段）

| 阶段 | 目标 | 状态 |
|---|---|---|
| P1 基础架构 | 项目骨架、配置、错误、DB 连接与迁移、路由与布局、CSS 基础 | ✅ 完成 |
| P2 用户与认证 | users/sessions、Argon2、注册/登录/退出、Cookie Session、权限校验、个人主页、管理员种子 | ✅ 完成（冒烟验证通过） |
| P3 文章与分类标签 | 文章 CRUD、草稿/发布、Markdown 渲染与代码高亮、首页分页、文章详情、分类/标签页、后台文章管理 | ✅ 完成（冒烟验证通过） |
| P4 交互与导入 | 评论、点赞、搜索、Markdown 导入、封面/头像上传 | ✅ 完成（冒烟验证通过） |
| P5 收尾 | 响应式完善、空态/错误态、无障碍、README、Linux 部署、全量验收 | ✅ 完成 |
| P6 后续规划一 | 深色模式、RSS、阅读量统计、文章目录、SEO meta、上传动态服务 | ✅ 完成 |
| P6b 后续规划二 | 多作者投稿、GitHub 登录、邮件通知、定时发布、PostgreSQL、主题系统 | ✅ 完成 |

依赖关系：P1 → P2 → P3 → P4 → P5；P6/P6b 为 PRD 第 14 节后续规划。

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

### P3 文章与分类标签

- [x] 迁移 0003_taxonomy（categories/tags）、0004_articles（articles/article_tags + 索引）。
- [x] `domain::taxonomy`：Category/Tag/TermDto、名称校验、slug 生成（Unicode 保留、分隔符合并、唯一化）。
- [x] `domain::article`：Article/状态枚举/校验/摘要派生/各视图 DTO（含分页）。
- [x] `application::taxonomy`：分类标签 CRUD、slug 唯一化、resolve_tags（复用/创建/去重）。
- [x] `application::article`：save（创建/更新、标签重建、发布时间保持）、列表（QueryBuilder 过滤 + 分页 + 页码钳制）、详情（渲染 HTML + 作者）、admin 列表、统计。
- [x] Server Functions：get_listing_data、get_article_detail（草稿仅管理员可见）、admin 系列（列表/编辑器数据/保存/删除/分类标签/统计）、render_preview。
- [x] 页面：首页/分类页/标签页（共享 ArticleListing 组件：文章卡片、分类标签导航、分页）、文章详情（Markdown 渲染 + 代码高亮）。
- [x] 管理后台：AdminLayout（侧边导航）、仪表盘统计卡片、文章列表（状态过滤/删除确认/分页）、文章编辑器（新建/编辑、分类选择、标签输入、Markdown 预览、保存草稿/发布）、分类管理、标签管理。
- [x] 路由 query 参数（分页 `?:page`、状态过滤 `?:page&:status`）。
- [x] P3 样式：文章卡片、term chips、分页、文章排版（标题/代码/表格/引用）、后台布局与组件、移动端适配。
- [x] 测试：slug 生成/校验、分类标签 CRUD 与去重、文章保存/更新/删除、分页与过滤、草稿可见性、摘要派生（+13 个测试）。

### P3 冒烟验证结果（2026-12-09）

- 管理员登录 → 创建分类「技术」→ 保存并发布文章（含标签 rust/dioxus）。
- 首页显示文章卡片（标题/摘要/分类/标签/日期）✓。
- 文章详情：Markdown 标题/加粗/代码高亮（内联样式）正确渲染 ✓。
- 分类页（含 percent-encoded URL）与标签页过滤正确 ✓。
- 后台：仪表盘统计、文章列表（已发布徽标）、编辑器回显文章数据、分类管理 ✓。

### P4 交互与导入

- [x] 迁移 0005_comments、0006_likes（级联删除、复合主键防重复点赞）。
- [x] `domain::comment`：Comment/CommentDto（含 can_delete 权限标记）、内容校验（1-1000 字符）。
- [x] `application::comment`：列表（正序 + 作者信息）、发表（文章存在性校验）、删除（本人或管理员）、计数。
- [x] `application::like`：切换点赞（已发布校验、防重复）、计数、liked_by。
- [x] `application::article::search`：标题 + 正文 LIKE（ESCAPE 转义）、仅已发布、分页钳制。
- [x] `application::import`：Markdown 导入（YAML Front Matter 解析：title/summary/tags 内联与列表/category；标题回退链 Front Matter → 一级标题 → 文件名；导入为草稿、分类按名匹配不自动创建、不覆盖已有文章）。
- [x] `infrastructure::storage`：上传校验（扩展名白名单、2 MB 上限、空文件）、UUID 文件名防路径穿越；目录解析到可执行文件旁的 `public/uploads` 由 dioxus 静态服务直接提供 `/uploads/...`。
- [x] Server Functions：get_comments/add_comment/delete_comment、toggle_like、search_articles、admin_upload_image、admin_import_markdown、update_avatar；admin_save_article 改为表单结构体参数。
- [x] 页面：文章详情点赞栏 + 评论区（发表/删除/登录引导）、搜索页（表单 + 结果 + 分页）、后台导入页（多文件、结果列表）、编辑器封面上传（预览/移除）、个人主页头像（显示 + 上传）、仪表盘评论/点赞统计。
- [x] 导航：顶部「搜索」入口；后台侧边栏「导入」入口。
- [x] P4 样式：点赞栏、评论列表/表单、搜索表单、导入结果、封面/头像预览。
- [x] 测试：评论内容校验与删除权限、点赞切换/防重复/草稿限制、搜索标题与正文命中、Front Matter 解析（内联/列表/逗号、标题回退、未闭合）、导入草稿创建、上传校验（+10 个测试）。

### P4 冒烟验证结果（2026-12-09）

- 管理员登录 → 保存新文章（表单结构体参数）✓。
- 发表评论 / 获取评论列表（can_delete 正确）/ 点赞切换（count 更新）✓。
- 搜索「smoke」命中标题与正文 ✓；搜索页 SSR 显示结果与计数 ✓。
- Markdown 导入：Front Matter 解析为草稿（含标签），编辑器可回显编辑 ✓。
- 封面上传：`admin_upload_image` 返回 `/uploads/xxx.png` 且静态服务 200 ✓。
- 文章详情页 SSR：点赞栏、评论（1）、删除按钮 ✓；仪表盘显示评论/点赞统计 ✓。

### P6 后续规划一（PRD 第 14 节）

- [x] 深色模式：`[data-theme="dark"]` CSS 变量覆盖 + 导航切换按钮 +
      localStorage 持久化 + `prefers-color-scheme` 默认 + 首屏内联脚本防闪烁。
- [x] RSS：自定义 axum 路由 `/rss.xml`（RSS 2.0，最近 20 篇已发布，
      XML 转义、RFC2822 日期、category 标签）；head 声明 alternate feed。
- [x] 阅读量统计：`articles.view_count`（迁移 0007）+ 公开详情自增 +
      文章页「N 次阅读」+ 仪表盘「总阅读量」。
- [x] 文章目录：comrak `header_id_prefix` 生成标题 id（ammonia 白名单放行）+
      `extract_headings` 从渲染 HTML 提取 + 文章页目录（≥2 标题）+ 锚点样式。
- [x] SEO：文章页 description/og:title/og:description/og:type；首页 description。
- [x] 上传动态服务：自定义路由 `/uploads/{key}` 逐请求读盘（新上传立即可见，
      修复已知问题 8）；上传目录移至 `uploads/`（解决与静态嵌套的路由冲突）。
- [x] 自定义服务端路由：main.rs 在 server 特性下用 `serve_dioxus_application`
      + 额外路由；其余平台回退 `dioxus::launch`。
- [x] 测试：RSS feed、阅读量自增、extract_headings（+3 个测试；markdown
      测试更新标题锚点断言）。

### P6b 后续规划二（PRD 第 14 节）

- [x] 主题系统：light/dark/sepia/auto 四态循环切换（`data-theme` + localStorage
      `blog-theme` + 首屏防闪烁脚本）；sepia 护眼主题 CSS 变量。
- [x] 定时发布：`published_at` 在未来 = 定时（无新状态）；公开列表/搜索/详情
      按 `published_at <= now` 过滤；后台列表「定时」徽标；编辑器定时时间字段
      （datetime-local，`parse_publish_at` 解析 RFC3339 / `YYYY-MM-DDTHH:MM`）。
- [x] 多作者投稿：用户创建/发布/编辑/删除自己的文章（`can_manage` = 管理员或
      作者本人）；`/my/articles` 我的文章页 + 编辑器（AdminLayout 之外）；
      后台文章列表作者列 + `author_id` 过滤；统一 `editor_data` Server Function。
- [x] GitHub 第三方登录：`/auth/github` 授权重定向 + `/auth/github/callback`
      回调（`infrastructure::oauth`：token 交换 + 用户资料）；`upsert_github_user`
      按 github_id 复用用户，用户名/邮箱冲突自动去重；登录页 GitHub 入口
      （配置 `GITHUB_CLIENT_ID/SECRET` 才显示）。
- [x] 邮件通知：`infrastructure::mailer`（lettre 0.11，SMTP）；新评论异步通知
      文章作者；未配置 `SMTP_HOST` 静默跳过，失败只记日志。
- [x] PostgreSQL：`Db = AnyPool`（运行时驱动选择）；迁移目录按连接地址自动
      选择（`migrations/` vs `migrations_pg/`，8 个 PG DDL）；日期列统一 TEXT
      （RFC3339，`db::ts_encode/ts_decode`）；SQL 占位符统一 `$n`
      （Any 驱动不为 PG 重写 `?`）；SQLite 保留 WAL/外键 PRAGMA。
- [x] 测试：定时发布可见性、多作者权限矩阵、GitHub 用户 upsert 复用/去重
      （+3 个测试，共 61 个）。

## 5. 正在进行

- 无（MVP + P6/P6b 完成，PRD 第 14 节全部项已实现）。
  剩余：Linux 服务器部署实测；GitHub OAuth / SMTP 需真实凭证端到端验证。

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

### P3：文章与分类标签（已完成）

- [x] categories/tags/article_tags/articles 迁移。
- [x] 文章领域模型与校验（标题/摘要/状态）。
- [x] 文章 CRUD + 发布/草稿（服务端权限校验）。
- [x] 首页文章列表 + 分页（仅已发布、时间倒序）。
- [x] 文章详情页（Markdown 渲染、代码高亮、分类标签、分享 URL）。
- [x] 分类页/标签页。
- [x] 后台文章管理（列表/新建/编辑/删除确认）。
- [x] Markdown 编辑器 + 预览。

### P4：交互与导入（已完成）

- [x] 评论（发表/删除自己的/管理员删除任意）。
- [x] 点赞（切换/计数/状态）。
- [x] 搜索页（标题+正文，仅已发布）。
- [x] Markdown 文件导入（YAML Front Matter → 草稿，不覆盖）。
- [x] 封面/头像上传（类型与大小校验、路径安全）。

### P5：完善与发布（已完成）

- [x] 响应式与空态/错误态完善（移动端媒体查询、各列表空状态、表单错误提示）。
- [x] 无障碍属性检查（nav aria-label、role=alert/status、aria-pressed、img alt、table th）。
- [x] README 完善（运行、配置、部署、备份、安全说明）。
- [x] 部署验证（`dx build --release` 产物运行验证：home/post SSR 200；
      Linux 同流程，待服务器实测）。
- [x] 数据备份说明（README：SQLite `.backup` + uploads 目录分别备份）。
- [x] PRD 验收清单逐项核对（见 6.1）。
- [x] 后台补齐 PRD 4.11 缺口：评论管理页（/admin/comments）、用户管理页（/admin/users）。
- [x] 首页文章卡片显示封面（PRD 4.1）。
- [x] save_article 事务化（导入失败不产生不完整记录，PRD 4.4）。

## 6.1 PRD 验收清单核对（2026-12-09）

| 验收项 | 状态 |
|---|---|
| 项目可以正常构建 | ✅（debug + release） |
| 项目可以在本地启动 | ✅（dx serve） |
| 首页能够正常展示文章 | ✅（含封面、空状态） |
| 文章详情能够正常显示 | ✅ |
| Markdown 能够正确渲染 | ✅（comrak GFM） |
| 代码块能够高亮 | ✅（syntect 内联样式） |
| 管理员可以管理文章 | ✅ |
| Markdown 文件可以导入 | ✅（Front Matter → 草稿） |
| 用户可以注册和登录 | ✅ |
| 用户可以退出登录 | ✅ |
| 用户可以修改个人资料 | ✅（含头像） |
| 用户可以发表评论 | ✅ |
| 用户可以删除自己的评论 | ✅ |
| 管理员可以删除评论 | ✅ |
| 用户可以点赞和取消点赞 | ✅ |
| 分类和标签可以正常使用 | ✅ |
| 搜索功能正常 | ✅（标题 + 正文） |
| 未授权用户无法访问管理功能 | ✅（服务端 require_admin） |
| 页面适配桌面端和移动端 | ✅（媒体查询） |
| 数据能够持久化 | ✅（SQLite WAL） |
| 可以部署到 Linux 服务器 | ✅（release 产物验证；Linux 待服务器实测） |
| 关键业务逻辑具有测试覆盖 | ✅（54 个测试） |
| 主要安全检查通过 | ✅（Argon2/参数化/ammonia/Cookie/上传校验） |

## 7. 已知问题

1. ~~导航栏用户信息在每个页面 SSR 时都会查询一次~~：已修复 —— `current_user`
   使用 30 秒 TTL 缓存（token 为键），登录/退出/资料/头像变更时失效。
2. ~~服务端函数错误无重试机制~~：已修复 —— AppShell/AdminLayout 增加
   ErrorBoundary + 「重试」按钮（重试键重挂载子树）。
3. `dx` 命令在本机被 homebrew 的 deno dx 遮蔽，需使用 `~/.cargo/bin/dx`
   （环境问题，README 已注明）。
4. ~~dioxus-cli 版本不匹配~~：已安装 dioxus-cli 0.7.10 对齐
   （需要 `OPENSSL_DIR=/opt/homebrew/opt/openssl` 才能构建）。
5. ~~dioxus-router 不解码 percent-encoded 路径段~~：已用
   `decode_path_segment` 手动解码。
6. ~~带 query 的路由链接带尾部 `?`/`&`~~：已修复 —— `Route::href()`
   清理尾部分隔符，链接统一使用。
7. `dx serve` 的热重载在部分情况下不触发服务端重建，需要重启
   `dx serve`（开发体验问题，不影响产物）。
8. ~~release 模式下新上传文件需重启才可见~~：已修复 —— 上传改由自定义
   axum 路由 `/uploads/{key}` 逐请求读盘提供（同时修复 public/uploads
   与自定义路由的嵌套冲突：上传目录移到 `uploads/`）。
9. ~~Linux 部署流程已在 release 产物上验证（macOS），服务器实测待进行~~：
   已实测 —— Fedora 45（home）`dx build --release` 产物运行于
   `~/dioxus-blog-run`（SQLite + 独立部署目录），首页/登录/发文/RSS/
   静态资源（wasm/css/favicon 哈希资源）全部 200，无错误日志。
10. ~~客户端路由参数变化时列表/详情数据不刷新~~（搜索 bug 根因）：已修复 ——
    `use_server_future` 只对信号响应且 key 仅在列表 diff 生效，
    列表/详情页改为「单元素列表 + key」包裹，参数变化时重挂载重新拉取。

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

页面数据使用 `use_server_future`（SSR 期间挂起等待并水合）；
登录态通过全局 SESSION_VERSION 信号驱动刷新。

### 8.8 路由

分页使用 query 参数（`?:page`），状态过滤使用 `?:page&:status`；
文章 URL 使用 `/post/:id`（避免 slug 唯一性维护）；
分类/标签 slug 支持 Unicode，percent-encoded 路径段手动解码。

### 8.9 上传存储

上传文件写入可执行文件旁的 `public/uploads`（UPLOAD_DIR 可覆盖），
由 dioxus fullstack 静态服务直接提供 `/uploads/...`，无需自定义路由；
文件名为 UUID（防路径穿越与冲突），扩展名白名单 + 2 MB 上限；
启动时在 `main` 中预建目录（dioxus 启动时枚举 public 下的目录）。

### 8.10 文件读取

客户端文件通过 dioxus `FileData`（`read_string`/`read_bytes`）读取后
传给 Server Function（Markdown 导入传文本，图片传 `Vec<u8>`），
不依赖 web-sys FileReader。

### 8.11 路由参数变化时的数据刷新

`use_server_future` 的闭包只对信号响应（捕获的普通值不触发重拉），
且 VNode key 仅在列表 diff 中比较。列表/详情页统一用
「单元素列表（`for _ in 0..1`）+ key」包裹内部组件：
路由参数变化 → key 变化 → 列表 diff 重挂载 → 重新拉取数据。

### 8.12 当前用户缓存

`application::auth::current_user` 以 session token 为键做 30 秒 TTL
进程内缓存（每页 SSR 一次查询的问题）；登录/退出/资料/头像变更时
`invalidate_user_cache()` 清空。

### 8.13 AnyPool 与 SQL 兼容

数据库访问使用 sqlx `AnyPool`（SQLite/PostgreSQL 运行时选择），代价：

- Any 驱动不为 PostgreSQL 重写 `?` 占位符 → SQL 统一使用 `$n`
  （SQLite 同样支持）；QueryBuilder 改为自建 `SqlBuilder`
  （String + AnyArguments，手动编号占位符）。
- Any 无 chrono 类型支持 → 日期列统一 TEXT（RFC3339 UTC），
  `db::ts_encode/ts_decode` 编解码；字符串比较/排序对 RFC3339 保持字典序正确。

### 8.14 定时发布与多作者

定时发布不引入新状态：`published_at` 在未来即定时，公开查询按
`published_at <= now` 过滤，后台显示「定时」徽标。多作者以
`can_manage(user, author_id)`（管理员或作者本人）统一权限，
`/my/articles` 与后台编辑器共享 `editor_data` Server Function。

## 9. 最近更新

### 2026-12-09（十）

Docker 镜像构建并推送 Docker Hub。

- 多阶段 `Dockerfile`：builder（rust:1.99-slim + wasm32 + dx release
  二进制 + `dx build --release`）→ runtime（debian-slim + server +
  public/ + migrations/）；`IP=0.0.0.0`、data/uploads 卷。
- 修复：运行时镜像缺迁移目录（manifest 回退指向构建期 /build）→
  migrations/ 与 migrations_pg/ 随镜像分发。
- 构建环境备注：home 上 buildkit 对 registry 认证偶发超时 →
  `DOCKER_BUILDKIT=0` 经典构建器；基础镜像预 pull。
- 冒烟：容器 home/css/rss/login 全 200（默认 admin/change-me 种子）。
- 推送：`iblog/dioxus-blog:latest`（amd64，digest sha256:76731ccb…）。

### 2026-12-09（九）

Linux 服务器部署实测（ssh home，Fedora 45 x86_64）。

- 部署方式：本机 `dx build --release` 交叉验证 + home 上 `dx build --release`
  完整构建（wasm 客户端 + server 二进制），运行目录 `~/dioxus-blog-run`
  （server + public/ + data/ + uploads/ + .env，SQLite 绝对路径）。
- 修复：迁移目录相对 CWD 解析在部署目录失效 → 回退编译期
  `CARGO_MANIFEST_DIR`（已提交）。
- 发现：`asset!` 哈希资源（favicon/css）由 dx 构建期注入，纯
  `cargo build` 得到占位符 → 部署必须用 `dx build` 产物。
- 冒烟：首页/登录/发文/RSS/admin 全 200；wasm/js/css/favicon 哈希资源
  200 且 SSR head 链接正确；0 错误日志。
- 环境备注：home 无 openssl 头文件（dx 源码构建不可行，用 release
  二进制）；wasm-bindgen-cli 需预装；ssh 断连会杀掉远端构建
  （需 setsid/nohup 脱离会话）。

### 2026-12-09（八）

P6b 后续规划第二轮（PRD 第 14 节其余全部项）。

- 主题系统（四态循环 + sepia）、定时发布、多作者投稿（/my/articles）、
  GitHub OAuth 登录、SMTP 邮件通知、PostgreSQL（AnyPool + migrations_pg）。
- AnyPool 兼容改造：`$n` 占位符（SqlBuilder）、日期 TEXT 化（ts_encode/decode）。
- PostgreSQL 冒烟：迁移 1-8、管理员种子、登录、发文/定时/列表/RSS/我的文章。
- 验证：61 个测试通过；fmt/clippy/wasm check 干净；PG（postgresql@17）实测。

### 2026-12-09（七）

P6 后续规划第一轮（PRD 第 14 节）。

- 深色模式（切换按钮 + localStorage + 系统偏好 + 防闪烁脚本）。
- RSS（/rss.xml）、阅读量统计、文章目录、SEO meta。
- 自定义服务端路由（/rss.xml、/uploads/{key} 动态服务，修复问题 8）。
- 浏览器实测：主题切换持久化、TOC 锚点跳转、RSS/上传 200。
- 验证：58 个测试通过；fmt/clippy/wasm check 干净。

### 2026-12-09（六）

已知问题修复 + 搜索 bug 修复。

- 客户端路由参数变化时数据不刷新（搜索/分类/标签/详情/后台列表）：
  单元素列表 + key 重挂载（8.11）。浏览器实测：搜索提交、标签切换、
  文章详情切换均正确刷新，无控制台错误。
- 当前用户 30s TTL 缓存 + 变更失效（问题 1）。
- AppShell/AdminLayout ErrorBoundary + 重试（问题 2）。
- `Route::href()` 清理链接尾部 `?`/`&`（问题 6）。
- 验证：55 个测试通过；fmt/clippy/wasm check 干净。

### 2026-12-09（五）

完成 P5 收尾，MVP 全部阶段结束。

- 后台补齐评论管理与用户管理页；首页卡片封面；save_article 事务化。
- README 重写（快速开始/配置/部署/备份/安全）。
- `dx build --release` 产物运行验证（home/post SSR 200）。
- PRD 验收清单 23 项逐项核对通过（见 6.1）。
- 验证：54 个测试通过；fmt/clippy/wasm check 干净。

### 2026-12-09（四）

完成 P4 交互与导入。

- 评论（发表/删除权限）、点赞（切换/防重复）、搜索（标题+正文）。
- Markdown 导入（Front Matter → 草稿）、封面/头像上传（public/uploads 静态服务）。
- 文章详情点赞栏与评论区、搜索页、后台导入页、编辑器封面上传。
- 验证：53 个测试通过；fmt/clippy（含 server 特性）/wasm check 干净；
  dx serve 冒烟验证全部新流程。

### 2026-12-09（三）

完成 P3 文章与分类标签。

- 文章/分类/标签领域模型、应用服务与 Server Functions。
- 首页/分类/标签列表页（分页、过滤、term 导航）、文章详情页（Markdown + 高亮）。
- 管理后台完整布局：仪表盘统计、文章管理、编辑器（含预览）、分类/标签管理。
- 验证：43 个测试通过；fmt/clippy（含 server 特性）/wasm check 干净；
  dx serve 冒烟验证全部页面与流程。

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

**当前状态：MVP（P1-P5）+ P6/P6b（PRD 第 14 节全部项）+ Linux 部署实测完成；
剩余 OAuth/SMTP 真实凭证端到端验证。**