-- GitHub OAuth 身份
ALTER TABLE users ADD COLUMN github_id TEXT UNIQUE;
