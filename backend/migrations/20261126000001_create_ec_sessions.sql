-- Additive server-side session table for EasyConnect Rust backend.
-- Coexists safely alongside legacy Laravel `sessions` table during parallel staging.
CREATE TABLE IF NOT EXISTS ec_sessions (
    id CHAR(64) NOT NULL PRIMARY KEY,
    user_id BIGINT UNSIGNED NULL,
    active_workspace_public_id CHAR(26) NULL,
    active_workspace_role VARCHAR(20) NULL,
    csrf_token CHAR(64) NOT NULL,
    data JSON NULL,
    ip_address VARCHAR(45) NULL,
    user_agent VARCHAR(512) NULL,
    expires_at DATETIME NOT NULL,
    last_activity_at DATETIME NOT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_ec_sessions_user_id (user_id),
    INDEX idx_ec_sessions_expires_at (expires_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
