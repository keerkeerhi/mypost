CREATE TABLE collections (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE requests (
    id TEXT PRIMARY KEY,
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    method TEXT NOT NULL DEFAULT 'GET',
    url TEXT NOT NULL DEFAULT '',
    params_json TEXT NOT NULL DEFAULT '[]',
    headers_json TEXT NOT NULL DEFAULT '[]',
    body_type TEXT NOT NULL DEFAULT 'none',
    body TEXT NOT NULL DEFAULT '',
    auth_type TEXT NOT NULL DEFAULT 'none',
    auth_token TEXT NOT NULL DEFAULT '',
    auth_username TEXT NOT NULL DEFAULT '',
    auth_password TEXT NOT NULL DEFAULT '',
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX requests_collection_idx ON requests(collection_id, position, updated_at);

CREATE TABLE environments (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    variables_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE history (
    id TEXT PRIMARY KEY,
    request_name TEXT NOT NULL,
    method TEXT NOT NULL,
    url TEXT NOT NULL,
    status INTEGER,
    status_text TEXT NOT NULL DEFAULT '',
    duration_ms INTEGER NOT NULL DEFAULT 0,
    size INTEGER NOT NULL DEFAULT 0,
    request_json TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX history_created_idx ON history(created_at DESC);

CREATE TABLE app_meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

INSERT INTO environments (id, name, variables_json)
VALUES ('env-local', '本地环境', '[{"id":"var-host","key":"base_url","value":"https://postman-echo.com","enabled":true,"secret":false}]');
INSERT INTO app_meta (key, value) VALUES ('active_environment_id', 'env-local');

INSERT INTO collections (id, name) VALUES ('collection-getting-started', '我的集合');
INSERT INTO requests (
    id, collection_id, name, method, url, params_json, headers_json, body_type, position
) VALUES (
    'request-welcome', 'collection-getting-started', '示例请求', 'GET', '{{base_url}}/get',
    '[{"id":"param-welcome","key":"source","value":"mypost","enabled":true}]',
    '[{"id":"header-welcome","key":"Accept","value":"application/json","enabled":true}]',
    'none', 0
);
