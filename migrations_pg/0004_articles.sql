-- 文章与标签关联
CREATE TABLE articles (
    id           BIGSERIAL PRIMARY KEY,
    title        TEXT    NOT NULL,
    summary      TEXT    NOT NULL DEFAULT '',
    content_md   TEXT    NOT NULL,
    cover_path   TEXT,
    status       TEXT    NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published')),
    category_id  BIGINT  REFERENCES categories(id) ON DELETE SET NULL,
    author_id    BIGINT  NOT NULL REFERENCES users(id),
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    published_at TEXT
);

CREATE INDEX idx_articles_published ON articles(status, published_at DESC);
CREATE INDEX idx_articles_category ON articles(category_id);
CREATE INDEX idx_articles_author ON articles(author_id);

CREATE TABLE article_tags (
    article_id BIGINT NOT NULL REFERENCES articles(id) ON DELETE CASCADE,
    tag_id     BIGINT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (article_id, tag_id)
);

CREATE INDEX idx_article_tags_tag ON article_tags(tag_id);
