use std::sync::Arc;

use cluemind_server::routes::AppStateInner;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "cluemind_server=debug".into()),
        )
        .init();

    let config = cluemind_server::config::ServerConfig::from_env();

    // Ensure data directory exists
    std::fs::create_dir_all(&config.data_dir).expect("Failed to create data directory");

    let db = cluemind_server::db::Database::new(&config.db_path(), &config.data_dir)
        .expect("Failed to initialize database");

    let state = Arc::new(AppStateInner {
        db,
        token: config.token.clone(),
        max_upload_size: config.max_upload_size,
    });

    let cors_layer = if config.cors_origins.is_empty() {
        tower_http::cors::CorsLayer::permissive()
    } else {
        let origins: Vec<_> = config.cors_origins.iter()
            .filter_map(|o| o.parse::<axum::http::HeaderValue>().ok())
            .collect();
        let mut layer = tower_http::cors::CorsLayer::new()
            .allow_methods([
                axum::http::Method::GET,
                axum::http::Method::POST,
                axum::http::Method::PUT,
                axum::http::Method::DELETE,
            ]);
        if !origins.is_empty() {
            layer = layer.allow_origin(origins);
        } else {
            layer = layer.allow_origin(tower_http::cors::Any);
        }
        layer
    };

    let app = cluemind_server::routes::create_router(state)
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(cors_layer);

    let addr = config.listen_addr();
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("Failed to bind to {}: {}", addr, e));

    tracing::info!("ClueMind Server v{} listening on {}", env!("CARGO_PKG_VERSION"), addr);
    tracing::info!("Health check: http://{}/health", addr);

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
