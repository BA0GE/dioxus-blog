# ---------- 构建阶段 ----------
# 完整构建（wasm 客户端 + server 二进制）需要 dx CLI：
# asset! 哈希资源由 dx 构建期注入，纯 cargo build 会得到占位符链接。
FROM rust:1.99-slim AS builder

RUN rustup target add wasm32-unknown-unknown

# dx CLI（release 二进制，避免源码编译需要 OpenSSL 头文件）。
ADD https://github.com/DioxusLabs/dioxus/releases/download/v0.7.10/dx-x86_64-unknown-linux-gnu.tar.gz /tmp/dx.tar.gz
RUN tar xzf /tmp/dx.tar.gz -C /usr/local/bin && rm /tmp/dx.tar.gz

WORKDIR /build
COPY . .

# dx build 会自行安装 wasm-bindgen-cli 并编译客户端 + 服务端。
RUN dx build --release

# ---------- 运行阶段 ----------
FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /build/target/dx/dioxus-blog/release/web/server ./server
COPY --from=builder /build/target/dx/dioxus-blog/release/web/public ./public
# 迁移目录随镜像分发（运行时按 CWD → 清单目录解析）。
COPY --from=builder /build/migrations ./migrations
COPY --from=builder /build/migrations_pg ./migrations_pg

RUN mkdir -p /app/data /app/uploads

# 默认 SQLite 部署；PostgreSQL 用 DATABASE_URL 覆盖。
ENV DATABASE_URL=sqlite:///app/data/blog.db?mode=rwc \
    UPLOAD_DIR=/app/uploads \
    ADMIN_USERNAME=admin \
    ADMIN_PASSWORD=change-me \
    SESSION_COOKIE_NAME=blog_session \
    SITE_URL=http://localhost:8080 \
    IP=0.0.0.0 \
    PORT=8080

EXPOSE 8080
VOLUME ["/app/data", "/app/uploads"]

CMD ["./server"]
