use std::path::Path;
use std::time::{Duration, Instant};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use reqwest::header::{HeaderName, HeaderValue, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqliteConnectOptions, sqlite::SqlitePoolOptions, FromRow, Row, SqlitePool};
use tauri::State;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeyValue {
    id: String,
    key: String,
    value: String,
    enabled: bool,
    #[serde(default)]
    secret: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiRequest {
    id: String,
    collection_id: String,
    name: String,
    method: String,
    url: String,
    params: Vec<KeyValue>,
    headers: Vec<KeyValue>,
    body_type: String,
    body: String,
    auth_type: String,
    auth_token: String,
    auth_username: String,
    auth_password: String,
}

#[derive(Debug, Serialize, FromRow)]
struct RequestRow {
    id: String,
    collection_id: String,
    name: String,
    method: String,
    url: String,
    params_json: String,
    headers_json: String,
    body_type: String,
    body: String,
    auth_type: String,
    auth_token: String,
    auth_username: String,
    auth_password: String,
}

impl RequestRow {
    fn into_request(self) -> ApiRequest {
        ApiRequest {
            id: self.id,
            collection_id: self.collection_id,
            name: self.name,
            method: self.method,
            url: self.url,
            params: parse_json(&self.params_json),
            headers: parse_json(&self.headers_json),
            body_type: self.body_type,
            body: self.body,
            auth_type: self.auth_type,
            auth_token: self.auth_token,
            auth_username: self.auth_username,
            auth_password: self.auth_password,
        }
    }
}

fn parse_json<T: serde::de::DeserializeOwned + Default>(value: &str) -> T {
    serde_json::from_str(value).unwrap_or_default()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Collection {
    id: String,
    name: String,
    requests: Vec<ApiRequest>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Environment {
    id: String,
    name: String,
    variables: Vec<KeyValue>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryItem {
    id: String,
    request_name: String,
    method: String,
    url: String,
    status: Option<u16>,
    status_text: String,
    duration_ms: u64,
    size: u64,
    request: ApiRequest,
    created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    collections: Vec<Collection>,
    environments: Vec<Environment>,
    active_environment_id: String,
    history: Vec<HistoryItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CollectionInput {
    id: Option<String>,
    name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HttpResponse {
    status: u16,
    status_text: String,
    headers: Vec<KeyValue>,
    body: String,
    body_base64: String,
    content_type: String,
    is_text: bool,
    duration_ms: u64,
    size: u64,
    url: String,
}

async fn init_pool(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(path)
                .create_if_missing(true)
                .foreign_keys(true),
        )
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

async fn load_snapshot_from(pool: &SqlitePool) -> Result<Snapshot, String> {
    let collection_rows = sqlx::query("SELECT id, name FROM collections ORDER BY created_at ASC")
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    let mut collections = Vec::with_capacity(collection_rows.len());
    for row in collection_rows {
        let id: String = row.get("id");
        let request_rows = sqlx::query_as::<_, RequestRow>(
            "SELECT id, collection_id, name, method, url, params_json, headers_json, body_type, body, auth_type, auth_token, auth_username, auth_password FROM requests WHERE collection_id = ?1 ORDER BY position ASC, updated_at DESC",
        )
        .bind(&id)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
        collections.push(Collection {
            id,
            name: row.get("name"),
            requests: request_rows
                .into_iter()
                .map(RequestRow::into_request)
                .collect(),
        });
    }

    let environment_rows =
        sqlx::query("SELECT id, name, variables_json FROM environments ORDER BY created_at ASC")
            .fetch_all(pool)
            .await
            .map_err(|e| e.to_string())?;
    let environments = environment_rows
        .into_iter()
        .map(|row| Environment {
            id: row.get("id"),
            name: row.get("name"),
            variables: parse_json::<Vec<KeyValue>>(row.get::<String, _>("variables_json").as_str()),
        })
        .collect();

    let active_environment_id =
        sqlx::query("SELECT value FROM app_meta WHERE key = 'active_environment_id'")
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?
            .map(|row| row.get::<String, _>("value"))
            .unwrap_or_default();

    let history_rows = sqlx::query(
        "SELECT id, request_name, method, url, status, status_text, duration_ms, size, request_json, created_at FROM history ORDER BY created_at DESC, rowid DESC LIMIT 200",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;
    let history = history_rows
        .into_iter()
        .filter_map(|row| {
            let request =
                serde_json::from_str::<ApiRequest>(row.get::<String, _>("request_json").as_str())
                    .ok()?;
            Some(HistoryItem {
                id: row.get("id"),
                request_name: row.get("request_name"),
                method: row.get("method"),
                url: row.get("url"),
                status: row
                    .get::<Option<i64>, _>("status")
                    .map(|value| value as u16),
                status_text: row.get("status_text"),
                duration_ms: row.get::<i64, _>("duration_ms").max(0) as u64,
                size: row.get::<i64, _>("size").max(0) as u64,
                request,
                created_at: row.get("created_at"),
            })
        })
        .collect();

    Ok(Snapshot {
        collections,
        environments,
        active_environment_id,
        history,
    })
}

#[tauri::command]
async fn load_snapshot(state: State<'_, AppState>) -> Result<Snapshot, String> {
    load_snapshot_from(&state.pool).await
}

#[tauri::command]
async fn save_collection(
    state: State<'_, AppState>,
    input: CollectionInput,
) -> Result<String, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("集合名称不能为空".into());
    }
    let id = input
        .id
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    sqlx::query(
        "INSERT INTO collections (id, name) VALUES (?1, ?2) ON CONFLICT(id) DO UPDATE SET name = excluded.name, updated_at = datetime('now')",
    )
    .bind(&id)
    .bind(name)
    .execute(&state.pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(id)
}

#[tauri::command]
async fn delete_collection(state: State<'_, AppState>, id: String) -> Result<(), String> {
    sqlx::query("DELETE FROM collections WHERE id = ?1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn save_request(state: State<'_, AppState>, request: ApiRequest) -> Result<String, String> {
    let name = request.name.trim();
    if name.is_empty() {
        return Err("请求名称不能为空".into());
    }
    if request.collection_id.is_empty() {
        return Err("请先选择请求所属的集合".into());
    }
    let id = if request.id.is_empty() {
        Uuid::new_v4().to_string()
    } else {
        request.id
    };
    let params = serde_json::to_string(&request.params).map_err(|e| e.to_string())?;
    let headers = serde_json::to_string(&request.headers).map_err(|e| e.to_string())?;
    sqlx::query(
        "INSERT INTO requests (id, collection_id, name, method, url, params_json, headers_json, body_type, body, auth_type, auth_token, auth_username, auth_password, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, (SELECT COALESCE(MAX(position), -1) + 1 FROM requests WHERE collection_id = ?2)) ON CONFLICT(id) DO UPDATE SET collection_id = excluded.collection_id, name = excluded.name, method = excluded.method, url = excluded.url, params_json = excluded.params_json, headers_json = excluded.headers_json, body_type = excluded.body_type, body = excluded.body, auth_type = excluded.auth_type, auth_token = excluded.auth_token, auth_username = excluded.auth_username, auth_password = excluded.auth_password, updated_at = datetime('now')",
    )
    .bind(&id)
    .bind(&request.collection_id)
    .bind(name)
    .bind(request.method.to_uppercase())
    .bind(request.url)
    .bind(params)
    .bind(headers)
    .bind(request.body_type)
    .bind(request.body)
    .bind(request.auth_type)
    .bind(request.auth_token)
    .bind(request.auth_username)
    .bind(request.auth_password)
    .execute(&state.pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(id)
}

#[tauri::command]
async fn delete_request(state: State<'_, AppState>, id: String) -> Result<(), String> {
    sqlx::query("DELETE FROM requests WHERE id = ?1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn save_environment(
    state: State<'_, AppState>,
    environment: Environment,
) -> Result<String, String> {
    let name = environment.name.trim();
    if name.is_empty() {
        return Err("环境名称不能为空".into());
    }
    let id = if environment.id.is_empty() {
        Uuid::new_v4().to_string()
    } else {
        environment.id
    };
    let variables = serde_json::to_string(&environment.variables).map_err(|e| e.to_string())?;
    sqlx::query(
        "INSERT INTO environments (id, name, variables_json) VALUES (?1, ?2, ?3) ON CONFLICT(id) DO UPDATE SET name = excluded.name, variables_json = excluded.variables_json, updated_at = datetime('now')",
    )
    .bind(&id)
    .bind(name)
    .bind(variables)
    .execute(&state.pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(id)
}

#[tauri::command]
async fn delete_environment(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let mut tx = state.pool.begin().await.map_err(|e| e.to_string())?;
    sqlx::query("DELETE FROM environments WHERE id = ?1")
        .bind(&id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    let active = sqlx::query("SELECT value FROM app_meta WHERE key = 'active_environment_id'")
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| e.to_string())?
        .map(|row| row.get::<String, _>("value"))
        .unwrap_or_default();
    if active == id {
        let next = sqlx::query("SELECT id FROM environments ORDER BY created_at LIMIT 1")
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| e.to_string())?
            .map(|row| row.get::<String, _>("id"))
            .unwrap_or_default();
        sqlx::query("INSERT INTO app_meta (key, value) VALUES ('active_environment_id', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value")
            .bind(next)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }
    tx.commit().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_active_environment(state: State<'_, AppState>, id: String) -> Result<(), String> {
    sqlx::query("INSERT INTO app_meta (key, value) VALUES ('active_environment_id', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn record_history(state: State<'_, AppState>, item: HistoryItem) -> Result<(), String> {
    let request = serde_json::to_string(&item.request).map_err(|e| e.to_string())?;
    let id = if item.id.is_empty() {
        Uuid::new_v4().to_string()
    } else {
        item.id
    };
    sqlx::query(
        "INSERT INTO history (id, request_name, method, url, status, status_text, duration_ms, size, request_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )
    .bind(id)
    .bind(item.request_name)
    .bind(item.method)
    .bind(item.url)
    .bind(item.status.map(i64::from))
    .bind(item.status_text)
    .bind(item.duration_ms as i64)
    .bind(item.size as i64)
    .bind(request)
    .execute(&state.pool)
    .await
    .map_err(|e| e.to_string())?;
    sqlx::query("DELETE FROM history WHERE id NOT IN (SELECT id FROM history ORDER BY created_at DESC, rowid DESC LIMIT 200)")
        .execute(&state.pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_history(state: State<'_, AppState>, id: String) -> Result<(), String> {
    sqlx::query("DELETE FROM history WHERE id = ?1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn clear_history(state: State<'_, AppState>) -> Result<(), String> {
    sqlx::query("DELETE FROM history")
        .execute(&state.pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn has_header(headers: &reqwest::header::HeaderMap, name: &'static str) -> bool {
    headers
        .keys()
        .any(|key| key.as_str().eq_ignore_ascii_case(name))
}

fn is_text_content(content_type: &str) -> bool {
    let value = content_type.to_ascii_lowercase();
    value.starts_with("text/")
        || value.contains("json")
        || value.contains("xml")
        || value.contains("javascript")
        || value.contains("x-www-form-urlencoded")
        || value.contains("svg")
        || value.is_empty()
}

#[tauri::command]
async fn send_http(
    request: ApiRequest,
    timeout_ms: u64,
    verify_tls: bool,
) -> Result<HttpResponse, String> {
    if request.url.trim().is_empty() {
        return Err("请输入请求 URL".into());
    }
    let method = reqwest::Method::from_bytes(request.method.to_ascii_uppercase().as_bytes())
        .map_err(|_| "不支持的请求方法".to_string())?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(timeout_ms.clamp(1_000, 300_000)))
        .connect_timeout(Duration::from_millis(timeout_ms.clamp(1_000, 30_000)))
        .redirect(reqwest::redirect::Policy::limited(10))
        .danger_accept_invalid_certs(!verify_tls)
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败：{e}"))?;

    let mut builder = client.request(method, request.url.trim());
    let query: Vec<(&str, &str)> = request
        .params
        .iter()
        .filter(|item| item.enabled && !item.key.trim().is_empty())
        .map(|item| (item.key.as_str(), item.value.as_str()))
        .collect();
    if !query.is_empty() {
        builder = builder.query(&query);
    }

    let mut request_headers = reqwest::header::HeaderMap::new();
    for item in request
        .headers
        .iter()
        .filter(|item| item.enabled && !item.key.trim().is_empty())
    {
        let name = HeaderName::from_bytes(item.key.trim().as_bytes())
            .map_err(|_| format!("请求头名称无效：{}", item.key))?;
        let value = HeaderValue::from_str(&item.value)
            .map_err(|_| format!("请求头内容无效：{}", item.key))?;
        request_headers.insert(name, value);
    }

    match request.auth_type.as_str() {
        "bearer" if !request.auth_token.is_empty() => {
            builder = builder.bearer_auth(request.auth_token);
        }
        "basic" => {
            builder = builder.basic_auth(request.auth_username, Some(request.auth_password));
        }
        _ => {}
    }

    match request.body_type.as_str() {
        "json" | "xml" | "text" | "raw" => {
            if !has_header(&request_headers, "content-type") {
                let content_type = match request.body_type.as_str() {
                    "json" => "application/json",
                    "xml" => "application/xml",
                    "text" => "text/plain; charset=utf-8",
                    _ => "application/octet-stream",
                };
                request_headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
            }
            builder = builder.body(request.body);
        }
        "form" => {
            let fields: Vec<(String, String)> = parse_json::<Vec<KeyValue>>(&request.body)
                .into_iter()
                .filter(|item| item.enabled && !item.key.trim().is_empty())
                .map(|item| (item.key, item.value))
                .collect();
            builder = builder.form(&fields);
        }
        "form-data" => {
            let mut form = reqwest::multipart::Form::new();
            for item in parse_json::<Vec<KeyValue>>(&request.body)
                .into_iter()
                .filter(|item| item.enabled && !item.key.trim().is_empty())
            {
                form = form.text(item.key, item.value);
            }
            builder = builder.multipart(form);
        }
        _ => {}
    }

    let started = Instant::now();
    let response = builder.headers(request_headers).send().await.map_err(|e| {
        if e.is_timeout() {
            "请求超时，请检查网络或在设置中增加超时时间".to_string()
        } else if e.is_connect() {
            format!("无法连接到服务器：{e}")
        } else {
            format!("请求失败：{e}")
        }
    })?;
    let status = response.status();
    let final_url = response.url().to_string();
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string();
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| KeyValue {
            id: Uuid::new_v4().to_string(),
            key: name.to_string(),
            value: value.to_str().unwrap_or("<binary>").to_string(),
            enabled: true,
            secret: false,
        })
        .collect::<Vec<_>>();
    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取响应失败：{e}"))?;
    let duration_ms = started.elapsed().as_millis() as u64;
    let size = bytes.len() as u64;
    let is_text = is_text_content(&content_type);
    let body = if is_text {
        String::from_utf8_lossy(&bytes).to_string()
    } else {
        String::new()
    };

    Ok(HttpResponse {
        status: status.as_u16(),
        status_text: status.canonical_reason().unwrap_or("").to_string(),
        headers,
        body,
        body_base64: BASE64.encode(&bytes),
        content_type,
        is_text,
        duration_ms,
        size,
        url: final_url,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            use tauri::Manager;
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let pool = tauri::async_runtime::block_on(init_pool(&dir.join("mypost.db")))?;
            app.manage(AppState { pool });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_snapshot,
            save_collection,
            delete_collection,
            save_request,
            delete_request,
            save_environment,
            delete_environment,
            set_active_environment,
            record_history,
            delete_history,
            clear_history,
            send_http
        ])
        .run(tauri::generate_context!())
        .expect("error while running Mypost");
}

#[cfg(test)]
mod tests {
    use super::is_text_content;

    #[test]
    fn detects_readable_response_content() {
        assert!(is_text_content("application/json; charset=utf-8"));
        assert!(is_text_content("text/html"));
        assert!(is_text_content("image/svg+xml"));
        assert!(!is_text_content("image/png"));
        assert!(!is_text_content("application/octet-stream"));
    }
}
