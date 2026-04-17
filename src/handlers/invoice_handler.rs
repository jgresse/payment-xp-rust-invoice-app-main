use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use crate::errors::AppResult;
use crate::models::invoice::{CreateInvoiceRequest, UpdateInvoiceRequest};
use crate::models::line_item::LineItemRequest;
use crate::models::payment::{PayRequest, RefundRequest};
use crate::services::invoice_service::InvoiceService;

/// Shared application state passed to every handler.
pub type AppState = Arc<InvoiceService>;

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    #[serde(rename = "customerName")]
    pub customer_name: Option<String>,
}

/// POST /api/invoices — create a new invoice.
pub async fn create_invoice(
    State(service): State<AppState>,
    Json(req): Json<CreateInvoiceRequest>,
) -> AppResult<impl IntoResponse> {
    println!("Handler: create_invoice called");
    let invoice = service.create_invoice(req).await?;
    Ok((StatusCode::CREATED, Json(invoice)))
}

/// GET /api/invoices — list all invoices.
pub async fn list_invoices(
    State(service): State<AppState>,
) -> AppResult<impl IntoResponse> {
    println!("Handler: list_invoices called");
    let invoices = service.list_invoices().await?;
    Ok(Json(invoices))
}

/// GET /api/invoices/:id — get invoice by ID.
pub async fn get_invoice(
    State(service): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<impl IntoResponse> {
    println!("Handler: get_invoice called for id={}", id);
    let invoice = service.get_invoice(id).await?;
    Ok(Json(invoice))
}

/// GET /api/invoices/number/:number — get invoice by number.
pub async fn get_invoice_by_number(
    State(service): State<AppState>,
    Path(number): Path<String>,
) -> AppResult<impl IntoResponse> {
    let invoice = service.get_invoice_by_number(number).await?;
    Ok(Json(invoice))
}

/// GET /api/invoices/search?customerName= — search invoices.
pub async fn search_invoices(
    State(service): State<AppState>,
    Query(params): Query<SearchQuery>,
) -> AppResult<impl IntoResponse> {
    let name = params.customer_name.unwrap_or_default();
    let invoices = service.search_invoices(name).await?;
    Ok(Json(invoices))
}

/// GET /api/invoices/status/:status — filter by status.
pub async fn get_invoices_by_status(
    State(service): State<AppState>,
    Path(status): Path<String>,
) -> AppResult<impl IntoResponse> {
    let invoices = service.get_invoices_by_status(status).await?;
    Ok(Json(invoices))
}

/// PUT /api/invoices/:id — update invoice.
pub async fn update_invoice(
    State(service): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateInvoiceRequest>,
) -> AppResult<impl IntoResponse> {
    println!("Handler: update_invoice called for id={}", id);
    let invoice = service.update_invoice(id, req).await?;
    Ok(Json(invoice))
}

/// DELETE /api/invoices/:id — delete invoice.
pub async fn delete_invoice(
    State(service): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<impl IntoResponse> {
    service.delete_invoice(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// POST /api/invoices/:id/line-items — add line item.
pub async fn add_line_item(
    State(service): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<LineItemRequest>,
) -> AppResult<impl IntoResponse> {
    let item = service.add_line_item(id, req).await?;
    Ok((StatusCode::CREATED, Json(item)))
}

/// PUT /api/invoices/:id/line-items/:item_id — update line item.
pub async fn update_line_item(
    State(service): State<AppState>,
    Path((id, item_id)): Path<(String, String)>,
    Json(req): Json<LineItemRequest>,
) -> AppResult<impl IntoResponse> {
    let item = service.update_line_item(id, item_id, req).await?;
    Ok(Json(item))
}

/// DELETE /api/invoices/:id/line-items/:item_id — delete line item.
pub async fn delete_line_item(
    State(service): State<AppState>,
    Path((id, item_id)): Path<(String, String)>,
) -> AppResult<impl IntoResponse> {
    service.delete_line_item(id, item_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// POST /api/invoices/:id/pay — pay invoice.
pub async fn pay_invoice(
    State(service): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<PayRequest>,
) -> AppResult<impl IntoResponse> {
    println!("Handler: pay_invoice called for id={}", id);
    let payment = service.pay_invoice(id, req.amount, req.reference).await?;
    Ok((StatusCode::CREATED, Json(payment)))
}

/// POST /api/invoices/:id/refund — refund invoice.
pub async fn refund_invoice(
    State(service): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<RefundRequest>,
) -> AppResult<impl IntoResponse> {
    let payment = service.refund_invoice(id, req.amount, req.reference).await?;
    Ok((StatusCode::CREATED, Json(payment)))
}
