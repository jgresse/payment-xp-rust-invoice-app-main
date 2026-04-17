use axum::{
    routing::{delete, get, post, put},
    Router,
};
use metrics_exporter_prometheus::PrometheusHandle;
use tower_http::services::ServeDir;

use crate::handlers::invoice_handler::{
    add_line_item, create_invoice, delete_invoice, delete_line_item, get_invoice,
    get_invoice_by_number, get_invoices_by_status, list_invoices, pay_invoice, refund_invoice,
    search_invoices, update_invoice, update_line_item, AppState,
};

/// Build the application router with all routes and shared state.
pub fn build_router(state: AppState, prometheus_handle: PrometheusHandle) -> Router {
    let invoice_routes = Router::new()
        .route("/", post(create_invoice).get(list_invoices))
        .route("/search", get(search_invoices))
        .route("/number/:number", get(get_invoice_by_number))
        .route("/status/:status", get(get_invoices_by_status))
        .route("/:id", get(get_invoice).put(update_invoice).delete(delete_invoice))
        .route("/:id/line-items", post(add_line_item))
        .route(
            "/:id/line-items/:item_id",
            put(update_line_item).delete(delete_line_item),
        )
        .route("/:id/pay", post(pay_invoice))
        .route("/:id/refund", post(refund_invoice))
        .with_state(state);

    Router::new()
        .nest("/api/invoices", invoice_routes)
        .route(
            "/metrics",
            get(move || {
                let handle = prometheus_handle.clone();
                async move { handle.render() }
            }),
        )
        .fallback_service(ServeDir::new("static"))
}
