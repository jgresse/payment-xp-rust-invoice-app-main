/// Application configuration loaded from environment variables.
pub struct AppConfig {
    pub database_url: String,
    pub server_port: u16,
    pub paypal_base_url: String,
    pub paypal_client_id: String,
    pub paypal_client_secret: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        AppConfig {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite::memory:".to_string()),
            server_port: std::env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
            paypal_base_url: std::env::var("PAYPAL_BASE_URL")
                .unwrap_or_else(|_| "https://api-m.sandbox.paypal.com".to_string()),
            paypal_client_id: std::env::var("PAYPAL_CLIENT_ID")
                .unwrap_or_else(|_| "dummy-client-id".to_string()),
            paypal_client_secret: std::env::var("PAYPAL_CLIENT_SECRET")
                .unwrap_or_else(|_| "dummy-secret".to_string()),
        }
    }
}
