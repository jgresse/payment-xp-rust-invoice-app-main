use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single line item on an invoice.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineItem {
    pub id: Uuid,
    pub invoice_id: Uuid,
    pub description: String,
    pub quantity: i64,
    pub unit_price: f64,
    pub total_price: f64,
    pub created_at: String,
}

/// Request body for adding or updating a line item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineItemRequest {
    pub description: String,
    pub quantity: i64,
    pub unit_price: f64,
}
