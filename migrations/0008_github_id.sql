-- GitHub OAuth 身份
ALTER TABLE users ADD COLUMN github_id TEXT;

-- 唯一约束用索引实现（SQLite 的 ADD COLUMN 不支持 UNIQUE）。
CREATE UNIQUE INDEX idx_users_github_id ON users(github_id);