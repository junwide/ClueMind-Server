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

    let app = cluemind_server::routes::create_router(state)
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(tower_http::cors::CorsLayer::permissive());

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
