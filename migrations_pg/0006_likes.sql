-- 点赞（同一用户对同一文章最多一条记录）
CREATE TABLE likes (
    article_id BIGINT    NOT NULL REFERENCES articles(id) ON DELETE CASCADE,
    user_id    BIGINT    NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (article_id, user_id)
);

CREATE INDEX idx_likes_user ON likes(user_id);
