use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;

fn create_app() -> (cluemind_server::routes::AppState, tempfile::TempDir) {
    let dir = tempfile::TempDir::new().unwrap();
    let db_path = dir.path().join("test.db");
    let db = cluemind_server::db::Database::new(&db_path, dir.path()).unwrap();
    let state = std::sync::Arc::new(cluemind_server::routes::AppStateInner {
        db,
        token: "test-secret-token".to_string(),
        max_upload_size: 10 * 1024 * 1024,
    });
    (state, dir)
}

fn auth_req(builder: http::request::Builder) -> http::request::Builder {
    builder.header("Authorization", "Bearer test-secret-token")
}

async fn send(state: cluemind_server::routes::AppState, req: Request<Body>) -> (StatusCode, String) {
    let router = cluemind_server::routes::create_router(state);
    let resp = router.oneshot(req).await.unwrap();
    let status = resp.status();
    let body = resp.into_body();
    let bytes = body.collect().await.unwrap().to_bytes();
    let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
    (status, text)
}

#[tokio::test]
async fn test_health_check() {
    let (state, _dir) = create_app();
    let req = Request::builder().uri("/health").body(Body::empty()).unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("\"status\":\"ok\""));
}

#[tokio::test]
async fn test_auth_required() {
    let (state, _dir) = create_app();
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"test"}"#))
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains("auth"));
}

#[tokio::test]
async fn test_auth_wrong_token() {
    let (state, _dir) = create_app();
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Authorization", "Bearer wrong")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"test"}"#))
        .unwrap();
    let (status, _) = send(state, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_create_text_drop() {
    let (state, _dir) = create_app();
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"hello from API"}"#))
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(body.contains("\"type\":\"text\""));
    assert!(body.contains("hello from API"));
}

#[tokio::test]
async fn test_create_url_drop() {
    let (state, _dir) = create_app();
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/url")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"url":"https://example.com","title":"Example"}"#))
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(body.contains("\"type\":\"url\""));
}

#[tokio::test]
async fn test_create_empty_text_validation() {
    let (state, _dir) = create_app();
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"   "}"#))
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("validation"));
}

#[tokio::test]
async fn test_list_drops_empty() {
    let (state, _dir) = create_app();
    let req = auth_req(Request::builder())
        .uri("/api/v1/drops")
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("\"total\":0"));
}

#[tokio::test]
async fn test_get_drop_after_create() {
    let (state, _dir) = create_app();

    // Create
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"find me"}"#))
        .unwrap();
    let (status, body) = send(state.clone(), req).await;
    assert_eq!(status, StatusCode::CREATED);
    let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
    let drop_id = parsed["id"].as_str().unwrap();

    // Get
    let req = auth_req(Request::builder())
        .uri(&format!("/api/v1/drops/{}", drop_id))
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::OK, "GET returned body: {}", body);
    assert!(body.contains("find me"));
}

#[tokio::test]
async fn test_delete_drop() {
    let (state, _dir) = create_app();

    // Create
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"to delete"}"#))
        .unwrap();
    let (_, body) = send(state.clone(), req).await;
    let drop_id = serde_json::from_str::<serde_json::Value>(&body).unwrap()["id"].as_str().unwrap().to_string();

    // Delete
    let req = auth_req(Request::builder())
        .method("DELETE")
        .uri(&format!("/api/v1/drops/{}", drop_id))
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(state.clone(), req).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Verify gone
    let req = auth_req(Request::builder())
        .uri(&format!("/api/v1/drops/{}", drop_id))
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(state, req).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_search_drops() {
    let (state, _dir) = create_app();

    for text in &["Rust programming", "Python data science"] {
        let req = auth_req(Request::builder())
            .method("POST")
            .uri("/api/v1/drops/text")
            .header("Content-Type", "application/json")
            .body(Body::from(format!(r#"{{"text":"{}"}}"#, text)))
            .unwrap();
        send(state.clone(), req).await;
    }

    let req = auth_req(Request::builder())
        .uri("/api/v1/drops/search?q=Rust")
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("\"total\":1"));
}
