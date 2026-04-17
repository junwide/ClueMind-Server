use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub data_dir: PathBuf,
    pub token: String,
    pub max_upload_size: usize,
    pub cors_origins: Vec<String>,
}

impl ServerConfig {
    pub fn from_env() -> Self {
        let host = std::env::var("CLUEMIND_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port: u16 = std::env::var("CLUEMIND_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3817);
        let data_dir = PathBuf::from(
            std::env::var("CLUEMIND_DATA_DIR").unwrap_or_else(|_| "./data".to_string()),
        );
        let token = std::env::var("CLUEMIND_TOKEN")
            .expect("CLUEMIND_TOKEN is required. Set it via environment variable.");
        let max_upload_size: usize = std::env::var("CLUEMIND_MAX_UPLOAD_SIZE")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(52_428_800); // 50MB
        // Comma-separated allowed origins, e.g. "https://app.example.com,chrome-extension://abc"
        // Empty string = permissive (allow all, for development only)
        let cors_origins = std::env::var("CLUEMIND_CORS_ORIGINS")
            .ok()
            .map(|s| s.split(',').map(|o| o.trim().to_string()).filter(|o| !o.is_empty()).collect())
            .unwrap_or_default();

        Self {
            host,
            port,
            data_dir,
            token,
            max_upload_size,
            cors_origins,
        }
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("index.db")
    }

    #[allow(dead_code)]
    pub fn assets_dir(&self) -> PathBuf {
        self.data_dir.join("assets")
    }

    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_config() -> ServerConfig {
        ServerConfig {
            host: "0.0.0.0".to_string(),
            port: 3817,
            data_dir: PathBuf::from("./data"),
            token: "test-token".to_string(),
            max_upload_size: 52_428_800,
            cors_origins: vec![],
        }
    }

    #[test]
    fn test_config_defaults() {
        let config = make_config();
        assert_eq!(config.host, "0.0.0.0");
        assert_eq!(config.port, 3817);
        assert_eq!(config.data_dir, PathBuf::from("./data"));
        assert_eq!(config.token, "test-token");
        assert_eq!(config.max_upload_size, 52_428_800);
    }

    #[test]
    fn test_config_helpers() {
        let config = ServerConfig {
            host: "127.0.0.1".to_string(),
            port: 9090,
            data_dir: PathBuf::from("/tmp/test-data"),
            token: "my-secret".to_string(),
            max_upload_size: 10_000_000,
            cors_origins: vec!["https://example.com".to_string()],
        };
        assert_eq!(config.listen_addr(), "127.0.0.1:9090");
        assert_eq!(config.db_path(), PathBuf::from("/tmp/test-data/index.db"));
        assert_eq!(config.assets_dir(), PathBuf::from("/tmp/test-data/assets"));
    }
}
