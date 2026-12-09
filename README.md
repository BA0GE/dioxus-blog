# Dioxus Blog

使用 Rust + Dioxus Fullstack 构建的现代化个人博客系统。

## 项目介绍

Dioxus Blog 是一个面向个人博主的博客程序：博主通过 Web 管理后台管理文章
（在线 Markdown 编辑、文件导入、分类标签、评论与用户管理），普通用户可以
注册账号、发表评论、点赞和维护个人主页。

全栈应用：同一 Rust crate 编译为 WASM 客户端与服务端二进制，
页面由服务端渲染（SSR）并水合，支持桌面端与移动端。

## 核心功能

### 博客前台

- 首页文章列表（分页、发布时间倒序、仅已发布）。
- 文章详情：Markdown 渲染（GFM）、代码块语法高亮、分类标签、封面。
- 分类页 / 标签页 / 搜索（标题 + 正文）。
- 评论系统（登录发表、本人或管理员删除）。
- 点赞系统（切换、计数、防重复）。
- 用户个人主页（头像、简介、注册时间、本人编辑）。
- 深色模式（localStorage + 系统偏好，首屏无闪烁）。
- 文章目录（渲染后标题锚点）与阅读量统计。
- RSS 订阅（`/rss.xml`）与 SEO meta（description / og）。

### 管理后台

- 仪表盘统计（文章 / 分类 / 标签 / 用户 / 评论 / 点赞）。
- 文章管理：新建、编辑、删除确认、草稿 / 发布、封面上传。
- Markdown 文件导入（YAML Front Matter → 草稿，不覆盖已有文章）。
- 评论管理、用户管理、分类管理、标签管理。

### 用户系统

- 注册 / 登录 / 退出（Argon2 密码哈希，数据库 Session + HttpOnly Cookie）。
- 资料管理（昵称、简介、头像上传）。
- 角色：admin（全部权限）、user（社区互动）。

## 技术栈

| 技术 | 用途 |
|---|---|
| Rust (stable) | 核心开发语言 |
| Dioxus 0.7 Fullstack | Web UI + SSR + Server Functions |
| SQLite (WAL) + SQLx 0.9 | 数据存储与访问 |
| comrak + syntect + ammonia | Markdown 渲染、代码高亮、HTML 清洗 |
| Argon2 (argon2 0.6) | 密码哈希 |
| CSS | 页面样式（无框架） |

## 环境要求

- Rust stable（rustup 安装）。
- Dioxus CLI **0.7.10**（与 dioxus 库版本对齐）：
  `cargo install dioxus-cli --version 0.7.10`
  （macOS 上构建 CLI 可能需要 `OPENSSL_DIR=/opt/homebrew/opt/openssl`）。
- 若 `dx` 被其他工具遮蔽（如 homebrew 的 deno），使用 `~/.cargo/bin/dx`。
- `wasm32-unknown-unknown` target：`rustup target add wasm32-unknown-unknown`。

## 快速开始

```bash
# 1. 配置环境变量（首次管理员种子等）
cp .env.example .env

# 2. 启动开发服务器（SSR + 热重载）
dx serve
# 打开 http://localhost:8080
```

首次启动时，如果用户表为空且配置了 `ADMIN_USERNAME` / `ADMIN_PASSWORD`，
会自动创建管理员账号。数据库与迁移在首次连接时自动初始化。

## 配置说明

全部通过环境变量管理（见 `.env.example`），不硬编码密钥：

| 变量 | 默认值 | 说明 |
|---|---|---|
| `DATABASE_URL` | `sqlite://data/blog.db?mode=rwc` | 数据库连接地址（SQLite 或 PostgreSQL） |
| `UPLOAD_DIR` | `uploads` | 上传目录（相对路径基于可执行文件解析） |
| `ADMIN_USERNAME` | — | 初始管理员用户名（仅用户表为空时生效） |
| `ADMIN_PASSWORD` | — | 初始管理员密码 |
| `SESSION_COOKIE_NAME` | `blog_session` | Session Cookie 名称 |
| `SITE_URL` | `http://localhost:8080` | 站点公开地址（RSS / og 链接） |
| `GITHUB_CLIENT_ID` / `GITHUB_CLIENT_SECRET` | — | GitHub OAuth（两者都配置时登录页显示 GitHub 登录） |
| `SMTP_HOST` 等 | — | SMTP 邮件通知（配置 `SMTP_HOST` 后新评论邮件通知文章作者） |
| `IP` / `PORT` | `127.0.0.1` / `8080` | 服务监听地址（dx serve / server 二进制） |

## 项目结构

```text
dioxus-blog/
├── migrations/          # 版本化数据库迁移（users/sessions/taxonomy/articles/comments/likes）
├── assets/styles/       # 全站样式
├── src/
│   ├── main.rs          # 入口（web + server 共用）
│   ├── app.rs           # 路由定义
│   ├── components/      # 布局与共享组件
│   ├── pages/           # 页面（前台 + admin/）
│   ├── domain/          # 领域模型、校验规则、DTO（纯，双端编译）
│   ├── application/     # 用例编排（仅原生/服务端）
│   ├── api/             # Server Functions（#[server]）
│   ├── infrastructure/  # db / auth / markdown / storage
│   ├── config.rs        # 环境变量配置
│   └── error.rs         # 统一错误类型
└── tests/               # 集成测试
```

分层依赖方向：`pages/components → api → application → domain`，
`infrastructure` 提供数据库、认证、渲染与存储能力。

## 开发与构建

```bash
cargo fmt --all -- --check                          # 格式
cargo clippy --all-targets                          # lint（默认特性）
cargo clippy --features server --all-targets        # lint（服务端）
cargo check --target wasm32-unknown-unknown --features web  # WASM 检查
cargo test                                         # 测试（54 个）
```

## Docker 部署

Docker Hub：`iblog/dioxus-blog`（amd64，多阶段构建）。

```bash
docker run -d -p 8080:8080 \
  -e ADMIN_PASSWORD=change-me \
  -e SITE_URL=https://example.com \
  -v blog-data:/app/data -v blog-uploads:/app/uploads \
  iblog/dioxus-blog:latest
```

- 默认 SQLite（`/app/data/blog.db`）；PostgreSQL 用 `DATABASE_URL` 覆盖。
- `data/` 与 `uploads/` 为卷，容器升级不丢数据。
- 镜像内已含 `migrations/`（迁移目录随镜像分发）。
- 构建：`docker build -t iblog/dioxus-blog .`（builder 阶段用 dx CLI
  完整构建 wasm 客户端 + server；home 上 buildkit 认证偶发超时，
  可用 `DOCKER_BUILDKIT=0` 经典构建器）。

## Linux 部署

```bash
# 1. 构建 release 产物（客户端 + 服务端）
dx build --release
# 产物：target/dx/dioxus-blog/release/web/
#   ├── server   # 服务端二进制
#   └── public/  # 静态资源（wasm/css/assets + uploads/）

# 2. 运行（与二进制同目录放置 public/，或用 DIOXUS_PUBLIC_PATH 指定）
PORT=8080 ./server
```

systemd 示例：

```ini
[Unit]
Description=Dioxus Blog
After=network.target

[Service]
WorkingDirectory=/srv/dioxus-blog
EnvironmentFile=/srv/dioxus-blog/.env
ExecStart=/srv/dioxus-blog/server
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

注意事项：

- `DATABASE_URL` 为相对路径时基于工作目录解析；部署时建议用绝对路径。
- 上传目录（`UPLOAD_DIR`，默认 `uploads/`）位于可执行文件旁，由服务端
  自定义路由 `/uploads/{key}` 提供，启动后新上传立即可见。
- 必须使用 `dx build` 产物运行（而非纯 `cargo build`）：`asset!` 引用
  的哈希资源（favicon/CSS 等）由 dx 在构建期注入，cargo 直编会得到
  占位符链接。
- 迁移目录按「当前工作目录 → 编译期清单目录」顺序解析，二进制可放在
  项目目录之外运行。

## 数据备份

数据库与上传资源分别备份：

```bash
# 数据库（含 WAL，建议先 checkpoint 或直接复制三件套）
sqlite3 data/blog.db ".backup backup/blog-$(date +%F).db"

# 上传资源
cp -r uploads backup/uploads-$(date +%F)
```

## 安全说明

- Argon2 密码哈希（无明文）。
- 服务端 Session + HttpOnly / SameSite=Lax Cookie（基础 CSRF 防护）。
- 所有管理操作服务端权限校验（不信任客户端角色）。
- SQL 全部参数化；Markdown HTML 经 ammonia 清洗（防 XSS）。
- 上传文件扩展名白名单 + 2 MB 上限 + UUID 文件名（防路径穿越）。

## 常见问题

### 普通用户可以发布文章吗？

不可以。个人博客定位，只有管理员可以发布文章；普通用户参与评论、点赞与资料管理。

### 支持导入 Markdown 吗？

支持。后台「导入」页选择 `.md` 文件（可多选），识别 YAML Front Matter
（title / summary / tags / category），未识别的元数据不会导致失败；
导入结果默认为草稿，不覆盖已有文章。

### 支持 PostgreSQL 吗？

支持。数据库访问使用 sqlx `AnyPool`（运行时选择驱动），迁移按连接地址自动
选择 `migrations/`（SQLite）或 `migrations_pg/`（PostgreSQL）。切换方式：

```bash
DATABASE_URL=postgres://user:pass@host:5432/blog_pg cargo run --features server
```

## 开发文档

| 文档 | 说明 |
|---|---|
| PRD.md | 产品需求和验收标准 |
| AGENTS.md | AI 编程协作规范 |
| PROJECT_STATUS.md | 项目状态和开发进度 |

## License

待确定。