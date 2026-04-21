use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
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

// --- Tests for sync API contract fixes ---

#[tokio::test]
async fn test_list_drops_returns_full_objects() {
    let (state, _dir) = create_app();

    // Create a text drop
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"sync test content"}"#))
        .unwrap();
    let (status, _) = send(state.clone(), req).await;
    assert_eq!(status, StatusCode::CREATED);

    // List drops — should return full Drop objects with content and metadata
    let req = auth_req(Request::builder())
        .uri("/api/v1/drops")
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::OK);

    let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(parsed["total"].as_u64().unwrap(), 1);
    let items = parsed["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);

    let drop = &items[0];
    // Must have nested content object (not flat contentType string)
    assert!(drop["content"].is_object());
    assert_eq!(drop["content"]["type"].as_str().unwrap(), "text");
    assert_eq!(drop["content"]["text"].as_str().unwrap(), "sync test content");
    // Must have nested metadata object
    assert!(drop["metadata"].is_object());
    assert!(drop["metadata"]["tags"].is_array());
    // Must have standard fields
    assert!(drop["id"].is_string());
    assert!(drop["createdAt"].is_string());
    assert!(drop["updatedAt"].is_string());
    assert_eq!(drop["status"].as_str().unwrap(), "raw");
}

#[tokio::test]
async fn test_list_drops_with_updated_since() {
    let (state, _dir) = create_app();

    // Create first drop
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"old drop"}"#))
        .unwrap();
    let (_, body) = send(state.clone(), req).await;
    let old_updated = serde_json::from_str::<serde_json::Value>(&body).unwrap()["updatedAt"]
        .as_str().unwrap().to_string();

    // Create second drop
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"new drop"}"#))
        .unwrap();
    send(state.clone(), req).await;

    // Query with updated_since = first drop's updatedAt — should return only the second
    let req = auth_req(Request::builder())
        .uri(&format!("/api/v1/drops?updated_since={}", urlencoding(old_updated)))
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(state, req).await;
    assert_eq!(status, StatusCode::OK);

    let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
    // At least the second drop should be returned (both might be if timestamps are equal)
    assert!(parsed["total"].as_u64().unwrap() >= 1);
    // The newest drop should be present
    let items = parsed["items"].as_array().unwrap();
    assert!(items.iter().any(|d| d["content"]["text"].as_str().unwrap() == "new drop"));
}

/// URL-encode special characters for query strings.
fn urlencoding(s: String) -> String {
    s.replace(':', "%3A").replace('+', "%2B")
}

#[tokio::test]
async fn test_update_drop_partial_status_only() {
    let (state, _dir) = create_app();

    // Create
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"original text"}"#))
        .unwrap();
    let (_, body) = send(state.clone(), req).await;
    let drop_id = serde_json::from_str::<serde_json::Value>(&body).unwrap()["id"]
        .as_str().unwrap().to_string();

    // Update status only
    let req = auth_req(Request::builder())
        .method("PUT")
        .uri(&format!("/api/v1/drops/{}", drop_id))
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"status":"processed"}"#))
        .unwrap();
    let (status, body) = send(state.clone(), req).await;
    assert_eq!(status, StatusCode::OK);

    // Verify: status changed, content preserved
    let updated: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(updated["status"].as_str().unwrap(), "processed");
    assert_eq!(updated["content"]["text"].as_str().unwrap(), "original text");
}

#[tokio::test]
async fn test_update_drop_with_content() {
    let (state, _dir) = create_app();

    // Create
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"old content"}"#))
        .unwrap();
    let (_, body) = send(state.clone(), req).await;
    let drop_id = serde_json::from_str::<serde_json::Value>(&body).unwrap()["id"]
        .as_str().unwrap().to_string();

    // Update content only
    let req = auth_req(Request::builder())
        .method("PUT")
        .uri(&format!("/api/v1/drops/{}", drop_id))
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"content":{"type":"text","text":"new content"}}"#))
        .unwrap();
    let (status, body) = send(state.clone(), req).await;
    assert_eq!(status, StatusCode::OK);

    let updated: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(updated["content"]["text"].as_str().unwrap(), "new content");
    // Status should remain unchanged
    assert_eq!(updated["status"].as_str().unwrap(), "raw");
}

#[tokio::test]
async fn test_update_drop_with_tags() {
    let (state, _dir) = create_app();

    // Create
    let req = auth_req(Request::builder())
        .method("POST")
        .uri("/api/v1/drops/text")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"text":"tagged content"}"#))
        .unwrap();
    let (_, body) = send(state.clone(), req).await;
    let drop_id = serde_json::from_str::<serde_json::Value>(&body).unwrap()["id"]
        .as_str().unwrap().to_string();

    // Update tags only
    let req = auth_req(Request::builder())
        .method("PUT")
        .uri(&format!("/api/v1/drops/{}", drop_id))
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"tags":["rust","sync"]}"#))
        .unwrap();
    let (status, body) = send(state.clone(), req).await;
    assert_eq!(status, StatusCode::OK);

    let updated: serde_json::Value = serde_json::from_str(&body).unwrap();
    let tags = updated["metadata"]["tags"].as_array().unwrap();
    assert_eq!(tags.len(), 2);
    assert_eq!(tags[0].as_str().unwrap(), "rust");
    assert_eq!(tags[1].as_str().unwrap(), "sync");
    // Content should remain unchanged
    assert_eq!(updated["content"]["text"].as_str().unwrap(), "tagged content");
}
