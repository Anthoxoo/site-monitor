PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL; --Write-Ahead Logging: Allows concurrent reads and writes without blocking each others
PRAGMA busy_timeout = 5000; -- Set how long a connection waits for a locked database to clear before throwing an error

-- targets Table
CREATE TABLE IF NOT EXISTS targets (
    id_url        INTEGER PRIMARY KEY AUTOINCREMENT,
    name          TEXT,                                  -- /status for the bot
    url           TEXT,                                  -- always http:// o https://
    current_state TEXT DEFAULT 'UNKNOWN',                -- 'UNKNOWN', 'UP', 'DOWN'
    created_at    TEXT,                                  -- When was created (ej. 2026-12-27T08:00:00Z)
    CONSTRAINT nn_targets_url CHECK (url IS NOT NULL),
    CONSTRAINT nn_targets_current_state CHECK (current_state IS NOT NULL),
    CONSTRAINT nn_targets_created_at CHECK (created_at IS NOT NULL),
    CONSTRAINT uu_targets_url UNIQUE (url),
    CONSTRAINT ck_targets_url CHECK (url LIKE 'http://%' OR url LIKE 'https://%'),
    CONSTRAINT ck_targets_current_state CHECK (current_state IN ('UNKNOWN', 'UP', 'DOWN'))
);

-- checks table
CREATE TABLE IF NOT EXISTS checks (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    id_url           INTEGER,
    utc_time_checked TEXT,
    ms_response_time INTEGER,                            -- NULL if error
    http_code        INTEGER,                            -- NULL if error
    error            TEXT,                               -- NULL or ('timeout', 'dns', 'ssl', 'refused', 'unknown')
    CONSTRAINT nn_checks_id_url CHECK (id_url IS NOT NULL),
    CONSTRAINT nn_checks_utc_time_checked CHECK (utc_time_checked IS NOT NULL),
    CONSTRAINT ck_checks_ms_response_time CHECK (ms_response_time IS NULL OR ms_response_time >= 0),
    CONSTRAINT ck_checks_http_code CHECK (http_code IS NULL OR (http_code >= 100 AND http_code <= 599)),
    CONSTRAINT ck_checks_error CHECK (error IS NULL OR error IN ('timeout', 'dns', 'ssl', 'refused', 'unknown')),
    CONSTRAINT ck_checks_mutex CHECK (
        (error IS NULL AND http_code IS NOT NULL AND ms_response_time IS NOT NULL)
        OR
        (error IS NOT NULL AND http_code IS NULL AND ms_response_time IS NULL)
    ),
    CONSTRAINT fk_checks_id_url FOREIGN KEY (id_url) REFERENCES targets(id_url) ON DELETE CASCADE
);

-- To get fastest select
CREATE INDEX IF NOT EXISTS idx_checks_target_time
ON checks(id_url, utc_time_checked);

-- incidents table
CREATE TABLE IF NOT EXISTS incidents (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    id_url       INTEGER,
    started_at   TEXT,                                   -- UTC RFC 3339
    resolved_at  TEXT,                                   -- NULL if 'DOWN'
    duration_sec INTEGER,                                -- filled when is 'UP'
    reason       TEXT,                                   -- 'timeout', 'dns', '503', etc.
    CONSTRAINT nn_incidents_id_url CHECK (id_url IS NOT NULL),
    CONSTRAINT nn_incidents_started_at CHECK (started_at IS NOT NULL),
    CONSTRAINT ck_incidents_duration_sec CHECK (duration_sec IS NULL OR duration_sec >= 0),
    CONSTRAINT ck_incidents_resolved_pair CHECK (
        (resolved_at IS NULL AND duration_sec IS NULL)
        OR
        (resolved_at IS NOT NULL AND duration_sec IS NOT NULL)
    ),
    CONSTRAINT fk_incidents_id_url FOREIGN KEY (id_url) REFERENCES targets(id_url) ON DELETE CASCADE
);

-- hourly_stats table
CREATE TABLE IF NOT EXISTS hourly_stats (
    id_url       INTEGER,
    hour_utc     TEXT,                                   -- ej. '2026-12-27T08:00:00Z'
    total_checks INTEGER DEFAULT 0,
    up_checks    INTEGER DEFAULT 0,
    avg_ms       REAL,
    CONSTRAINT pk_hourly_stats PRIMARY KEY (id_url, hour_utc),
    CONSTRAINT nn_hourly_stats_id_url CHECK (id_url IS NOT NULL),
    CONSTRAINT nn_hourly_stats_hour_utc CHECK (hour_utc IS NOT NULL),
    CONSTRAINT nn_hourly_stats_total_checks CHECK (total_checks IS NOT NULL),
    CONSTRAINT nn_hourly_stats_up_checks CHECK (up_checks IS NOT NULL),
    CONSTRAINT ck_hourly_stats_total_checks CHECK (total_checks >= 0),
    CONSTRAINT ck_hourly_stats_up_checks CHECK (up_checks >= 0 AND up_checks <= total_checks),
    CONSTRAINT ck_hourly_stats_avg_ms CHECK (avg_ms IS NULL OR avg_ms >= 0),
    CONSTRAINT fk_hourly_stats_id_url FOREIGN KEY (id_url) REFERENCES targets(id_url) ON DELETE CASCADE
);
