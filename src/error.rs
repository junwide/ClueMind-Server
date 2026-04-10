use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug)]
pub enum ServerError {
    Database(String),
    Serialization(String),
    Validation(String),
    Auth(String),
    NotFound(String),
    Io(String),
    Upload(String),
}

impl std::fmt::Display for ServerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerError::Database(msg) => write!(f, "Database error: {}", msg),
            ServerError::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            ServerError::Validation(msg) => write!(f, "Validation error: {}", msg),
            ServerError::Auth(msg) => write!(f, "Auth error: {}", msg),
            ServerError::NotFound(msg) => write!(f, "Not found: {}", msg),
            ServerError::Io(msg) => write!(f, "IO error: {}", msg),
            ServerError::Upload(msg) => write!(f, "Upload error: {}", msg),
        }
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let (status, kind) = match &self {
            ServerError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "database"),
            ServerError::Serialization(_) => (StatusCode::INTERNAL_SERVER_ERROR, "serialization"),
            ServerError::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validation"),
            ServerError::Auth(_) => (StatusCode::UNAUTHORIZED, "auth"),
            ServerError::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            ServerError::Io(_) => (StatusCode::INTERNAL_SERVER_ERROR, "io"),
            ServerError::Upload(_) => (StatusCode::BAD_REQUEST, "upload"),
        };

        let message = self.to_string();
        let body = json!({
            "error": {
                "kind": kind,
                "message": message,
            }
        });

        (status, axum::Json(body)).into_response()
    }
}

impl From<rusqlite::Error> for ServerError {
    fn from(e: rusqlite::Error) -> Self {
        ServerError::Database(e.to_string())
    }
}

impl From<serde_json::Error> for ServerError {
    fn from(e: serde_json::Error) -> Self {
        ServerError::Serialization(e.to_string())
    }
}

impl From<std::io::Error> for ServerError {
    fn from(e: std::io::Error) -> Self {
        ServerError::Io(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ServerError>;
