use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Payment type discriminant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentType {
    Payment,
    Refund,
}

impl std::fmt::Display for PaymentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentType::Payment => write!(f, "PAYMENT"),
            PaymentType::Refund => write!(f, "REFUND"),
        }
    }
}

/// A payment or refund record associated with an invoice.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    pub id: Uuid,
    pub invoice_id: Uuid,
    pub amount: f64,
    pub payment_type: String,
    pub reference: Option<String>,
    pub created_at: String,
}

/// Request body for paying an invoice.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayRequest {
    pub amount: f64,
    pub reference: Option<String>,
}

/// Request body for refunding a payment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundRequest {
    pub amount: f64,
    pub reference: Option<String>,
}
