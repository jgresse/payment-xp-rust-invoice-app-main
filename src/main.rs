mod clients;
mod config;
mod db;
mod errors;
mod handlers;
mod metrics;
mod models;
mod router;
mod services;

use std::sync::Arc;

use sqlx::sqlite::SqlitePoolOptions;

use crate::clients::paypal_client::PayPalClient;
use crate::config::AppConfig;
use crate::services::invoice_service::InvoiceService;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let config = AppConfig::from_env();

    println!("Starting Payment XP Rust Invoice App...");
    println!("Server port: {}", config.server_port);
    println!("Database URL: {}", config.database_url);

    let prometheus_handle = crate::metrics::init_metrics();

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .unwrap();

    println!("Database connected");

    let migration_sql = std::fs::read_to_string("migrations/0001_create_tables.sql")
        .unwrap();
    sqlx::raw_sql(&migration_sql)
        .execute(&pool)
        .await
        .unwrap();

    println!("Migrations applied");

    let paypal = Arc::new(PayPalClient::new(
        config.paypal_base_url,
        config.paypal_client_id,
        config.paypal_client_secret,
    ));

    let service = Arc::new(InvoiceService::new(pool, paypal));

    let app = router::build_router(service, prometheus_handle);

    let addr = format!("0.0.0.0:{}", config.server_port);
    println!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap();

    axum::serve(listener, app)
        .await
        .unwrap();
}
