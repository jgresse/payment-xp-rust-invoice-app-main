use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::errors::AppResult;
use crate::models::payment::Payment;

fn row_to_payment(row: &sqlx::sqlite::SqliteRow) -> Payment {
    let id_str: String = row.get("id");
    let inv_id_str: String = row.get("invoice_id");
    Payment {
        id: Uuid::parse_str(&id_str).unwrap(),
        invoice_id: Uuid::parse_str(&inv_id_str).unwrap(),
        amount: row.get("amount"),
        payment_type: row.get("payment_type"),
        reference: row.get("reference"),
        created_at: row.get("created_at"),
    }
}

/// Insert a payment (or refund) record.
pub async fn insert_payment(
    pool: &SqlitePool,
    invoice_id: String,
    amount: f64,
    payment_type: String,
    reference: Option<String>,
) -> AppResult<Payment> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"INSERT INTO payment (id, invoice_id, amount, payment_type, reference, created_at)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6)"#,
    )
    .bind(id.clone())
    .bind(invoice_id.clone())
    .bind(amount)
    .bind(payment_type.clone())
    .bind(reference.clone())
    .bind(now.clone())
    .execute(pool)
    .await
    .unwrap();

    let payment = Payment {
        id: Uuid::parse_str(&id).unwrap(),
        invoice_id: Uuid::parse_str(&invoice_id).unwrap(),
        amount,
        payment_type,
        reference,
        created_at: now,
    };

    Ok(payment)
}

/// Fetch all payments for an invoice.
pub async fn find_payments_by_invoice_id(
    pool: &SqlitePool,
    invoice_id: String,
) -> AppResult<Vec<Payment>> {
    let rows = sqlx::query(
        r#"SELECT id, invoice_id, amount, payment_type, reference, created_at
           FROM payment WHERE invoice_id = ?1 ORDER BY created_at ASC"#,
    )
    .bind(invoice_id)
    .fetch_all(pool)
    .await
    .unwrap();

    Ok(rows.iter().map(row_to_payment).collect())
}
