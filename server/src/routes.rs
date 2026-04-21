use std::sync::Arc;

use axum::extract::{Multipart, Path, Query, State};
use axum::http::HeaderMap;
use axum::middleware::{self, Next};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::db::Database;
use crate::error::{Result, ServerError};
use crate::models::*;

pub type AppState = Arc<AppStateInner>;

pub struct AppStateInner {
    pub db: Database,
    pub token: String,
    pub max_upload_size: usize,
}

// --- Request types ---

#[derive(serde::Deserialize)]
pub struct CreateTextRequest {
    pub text: String,
}

#[derive(serde::Deserialize)]
pub struct CreateUrlRequest {
    pub url: String,
    pub title: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct ListQuery {
    pub status: Option<String>,
    pub updated_since: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

#[derive(serde::Deserialize)]
pub struct SearchQuery {
    pub q: String,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

/// Partial update request for PUT /api/v1/drops/:id.
/// All fields are optional — only provided fields are updated.
#[derive(serde::Deserialize)]
pub struct DropUpdateRequest {
    pub content: Option<serde_json::Value>,
    pub status: Option<String>,
    pub tags: Option<Vec<String>>,
}

impl ListQuery {
    pub fn capped_limit(&self) -> usize {
        self.limit.min(MAX_LIMIT)
    }
}

impl SearchQuery {
    pub fn capped_limit(&self) -> usize {
        self.limit.min(MAX_LIMIT)
    }
}

fn default_limit() -> usize { 50 }
const MAX_LIMIT: usize = 200;

/// Validate file extension — reject path separators and uncommon extensions.
fn validate_extension(ext: &str) -> Result<String> {
    if ext.contains('/') || ext.contains('\\') || ext.contains("..") || ext.is_empty() {
        return Err(ServerError::Validation("Invalid file extension".to_string()));
    }
    // Only allow alphanumeric extensions
    if !ext.chars().all(|c| c.is_alphanumeric()) {
        return Err(ServerError::Validation("Invalid file extension".to_string()));
    }
    Ok(ext.to_lowercase())
}

/// Read file field from multipart with size limit enforcement.
async fn read_file_field(
    field: axum::extract::multipart::Field<'_>,
    max_size: usize,
) -> Result<(Option<String>, Vec<u8>)> {
    let file_name = field.file_name().map(|s| s.to_string());
    let bytes = field.bytes().await.map_err(|e| {
        ServerError::Upload(format!("Failed to read file: {}", e))
    })?;
    if bytes.len() > max_size {
        return Err(ServerError::Upload(format!(
            "File too large: {} bytes (max: {})", bytes.len(), max_size
        )));
    }
    Ok((file_name, bytes.to_vec()))
}

// --- Auth middleware ---

pub async fn auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    request: axum::extract::Request,
    next: Next,
) -> Result<axum::response::Response> {
    // Skip auth for health check
    if request.uri().path() == "/health" {
        return Ok(next.run(request).await);
    }

    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ServerError::Auth("Missing Authorization header".to_string()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| ServerError::Auth("Invalid Authorization format. Use: Bearer <token>".to_string()))?;

    let token_bytes = token.as_bytes();
    let expected_bytes = state.token.as_bytes();

    // Constant-time comparison to prevent timing attacks
    if token_bytes.len() != expected_bytes.len()
        || !bool::from(token_bytes.ct_eq(expected_bytes))
    {
        return Err(ServerError::Auth("Invalid token".to_string()));
    }

    Ok(next.run(request).await)
}

// --- Route handlers ---

pub async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

pub async fn create_text_drop(
    State(state): State<AppState>,
    Json(body): Json<CreateTextRequest>,
) -> Result<impl IntoResponse> {
    if body.text.trim().is_empty() {
        return Err(ServerError::Validation("Text cannot be empty".to_string()));
    }

    let now = Utc::now();
    let drop = Drop {
        id: Uuid::new_v4(),
        content: DropContent::Text { text: body.text },
        metadata: DropMetadata {
            source: DropSource::Manual,
            tags: vec![],
            related_framework_ids: vec![],
        },
        created_at: now,
        updated_at: now,
        status: DropStatus::Raw,
    };

    state.db.create_drop(&drop)?;
    Ok((axum::http::StatusCode::CREATED, Json(drop)))
}

pub async fn create_url_drop(
    State(state): State<AppState>,
    Json(body): Json<CreateUrlRequest>,
) -> Result<impl IntoResponse> {
    if body.url.trim().is_empty() {
        return Err(ServerError::Validation("URL cannot be empty".to_string()));
    }

    let now = Utc::now();
    let drop = Drop {
        id: Uuid::new_v4(),
        content: DropContent::Url {
            url: body.url,
            title: body.title,
        },
        metadata: DropMetadata {
            source: DropSource::Browser,
            tags: vec![],
            related_framework_ids: vec![],
        },
        created_at: now,
        updated_at: now,
        status: DropStatus::Raw,
    };

    state.db.create_drop(&drop)?;
    Ok((axum::http::StatusCode::CREATED, Json(drop)))
}

pub async fn create_image_drop(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse> {
    let mut file_data: Option<Vec<u8>> = None;
    let mut file_name: Option<String> = None;
    let mut ocr_text: Option<String> = None;
    let max_size = state.max_upload_size;

    while let Some(field) = multipart.next_field().await.map_err(|e| {
        ServerError::Upload(format!("Multipart error: {}", e))
    })? {
        match field.name() {
            Some("file") => {
                let (name, data) = read_file_field(field, max_size).await?;
                file_name = name;
                file_data = Some(data);
            }
            Some("ocr_text") => {
                ocr_text = Some(field.text().await.map_err(|e| {
                    ServerError::Upload(format!("Failed to read ocr_text: {}", e))
                })?);
            }
            _ => {}
        }
    }

    let file_data = file_data.ok_or_else(|| ServerError::Validation("Missing file field".to_string()))?;
    let ext = validate_extension(
        file_name.as_deref().and_then(|n| n.rsplit('.').next()).unwrap_or("png")
    )?;

    let path = state.db.save_asset("images", &ext, &file_data)?;

    let now = Utc::now();
    let drop = Drop {
        id: Uuid::new_v4(),
        content: DropContent::Image { path, ocr_text },
        metadata: DropMetadata {
            source: DropSource::Manual,
            tags: vec![],
            related_framework_ids: vec![],
        },
        created_at: now,
        updated_at: now,
        status: DropStatus::Raw,
    };

    state.db.create_drop(&drop)?;
    Ok((axum::http::StatusCode::CREATED, Json(drop)))
}

pub async fn create_file_drop(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse> {
    let mut file_data: Option<Vec<u8>> = None;
    let mut file_name: Option<String> = None;
    let mut file_type: Option<String> = None;
    let max_size = state.max_upload_size;

    while let Some(field) = multipart.next_field().await.map_err(|e| {
        ServerError::Upload(format!("Multipart error: {}", e))
    })? {
        match field.name() {
            Some("file") => {
                let (name, data) = read_file_field(field, max_size).await?;
                file_name = name;
                file_data = Some(data);
            }
            Some("file_type") => {
                file_type = Some(field.text().await.map_err(|e| {
                    ServerError::Upload(format!("Failed to read file_type: {}", e))
                })?);
            }
            _ => {}
        }
    }

    let file_data = file_data.ok_or_else(|| ServerError::Validation("Missing file field".to_string()))?;
    let ext = validate_extension(
        file_name.as_deref().and_then(|n| n.rsplit('.').next()).unwrap_or("bin")
    )?;
    let ft = file_type.unwrap_or_else(|| ext.clone());

    let path = state.db.save_asset("files", &ext, &file_data)?;

    let now = Utc::now();
    let drop = Drop {
        id: Uuid::new_v4(),
        content: DropContent::File { path, file_type: ft },
        metadata: DropMetadata {
            source: DropSource::Manual,
            tags: vec![],
            related_framework_ids: vec![],
        },
        created_at: now,
        updated_at: now,
        status: DropStatus::Raw,
    };

    state.db.create_drop(&drop)?;
    Ok((axum::http::StatusCode::CREATED, Json(drop)))
}

pub async fn create_voice_drop(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse> {
    let mut file_data: Option<Vec<u8>> = None;
    let mut file_name: Option<String> = None;
    let mut transcription: Option<String> = None;
    let max_size = state.max_upload_size;

    while let Some(field) = multipart.next_field().await.map_err(|e| {
        ServerError::Upload(format!("Multipart error: {}", e))
    })? {
        match field.name() {
            Some("file") => {
                let (name, data) = read_file_field(field, max_size).await?;
                file_name = name;
                file_data = Some(data);
            }
            Some("transcription") => {
                transcription = Some(field.text().await.map_err(|e| {
                    ServerError::Upload(format!("Failed to read transcription: {}", e))
                })?);
            }
            _ => {}
        }
    }

    let file_data = file_data.ok_or_else(|| ServerError::Validation("Missing file field".to_string()))?;
    let ext = validate_extension(
        file_name.as_deref().and_then(|n| n.rsplit('.').next()).unwrap_or("wav")
    )?;

    let path = state.db.save_asset("voice", &ext, &file_data)?;

    let now = Utc::now();
    let drop = Drop {
        id: Uuid::new_v4(),
        content: DropContent::Voice { path, transcription },
        metadata: DropMetadata {
            source: DropSource::Manual,
            tags: vec![],
            related_framework_ids: vec![],
        },
        created_at: now,
        updated_at: now,
        status: DropStatus::Raw,
    };

    state.db.create_drop(&drop)?;
    Ok((axum::http::StatusCode::CREATED, Json(drop)))
}

pub async fn get_drop(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse> {
    let drop = state
        .db
        .get_drop(&id)?
        .ok_or_else(|| ServerError::NotFound(format!("Drop not found: {}", id)))?;
    Ok(Json(drop))
}

pub async fn list_drops(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<impl IntoResponse> {
    let result = state.db.list_full_drops(
        query.status.as_deref(),
        query.updated_since.as_deref(),
        query.capped_limit(),
        query.offset,
    )?;
    Ok(Json(result))
}

pub async fn search_drops(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<impl IntoResponse> {
    if query.q.trim().is_empty() {
        return Err(ServerError::Validation("Search query cannot be empty".to_string()));
    }
    let result = state.db.search_drops(&query.q, query.capped_limit(), query.offset)?;
    Ok(Json(result))
}

pub async fn update_drop(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(update): Json<DropUpdateRequest>,
) -> Result<impl IntoResponse> {
    let mut existing = state.db.get_drop(&id)?
        .ok_or_else(|| ServerError::NotFound(format!("Drop not found: {}", id)))?;

    if let Some(content) = update.content {
        existing.content = serde_json::from_value(content)
            .map_err(|e| ServerError::Validation(format!("Invalid content: {}", e)))?;
    }
    if let Some(tags) = update.tags {
        existing.metadata.tags = tags;
    }
    if let Some(status_str) = update.status {
        existing.status = serde_json::from_value(serde_json::Value::String(status_str))
            .map_err(|e| ServerError::Validation(format!("Invalid status: {}", e)))?;
    }
    existing.updated_at = Utc::now();

    let updated = state.db.update_drop(&existing)?;
    Ok(Json(updated))
}

pub async fn delete_drop(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse> {
    state.db.delete_drop(&id)?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

// --- Router builder ---

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/api/v1/drops/text", post(create_text_drop))
        .route("/api/v1/drops/url", post(create_url_drop))
        .route("/api/v1/drops/image", post(create_image_drop))
        .route("/api/v1/drops/file", post(create_file_drop))
        .route("/api/v1/drops/voice", post(create_voice_drop))
        .route("/api/v1/drops/search", get(search_drops))
        .route("/api/v1/drops", get(list_drops))
        .route("/api/v1/drops/:id", get(get_drop).put(update_drop).delete(delete_drop))
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .with_state(state)
}
