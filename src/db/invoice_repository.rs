use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::invoice::{CreateInvoiceRequest, Invoice, UpdateInvoiceRequest};

/// Insert a new invoice row (no line items — handled separately).
pub async fn insert_invoice(
    pool: &SqlitePool,
    req: CreateInvoiceRequest,
    invoice_id: String,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let status = "DRAFT".to_string();

    sqlx::query(
        r#"
        INSERT INTO invoice (id, invoice_number, customer_name, customer_email, status,
                             total_amount, paid_amount, due_date, notes, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
        "#,
    )
    .bind(invoice_id)
    .bind(req.invoice_number)
    .bind(req.customer_name)
    .bind(req.customer_email)
    .bind(status)
    .bind(0.0_f64)
    .bind(0.0_f64)
    .bind(req.due_date)
    .bind(req.notes)
    .bind(now.clone())
    .bind(now)
    .execute(pool)
    .await
    .unwrap();

    Ok(())
}

fn row_to_invoice(row: &sqlx::sqlite::SqliteRow) -> Invoice {
    let id_str: String = row.get("id");
    Invoice {
        id: Uuid::parse_str(&id_str).unwrap(),
        invoice_number: row.get("invoice_number"),
        customer_name: row.get("customer_name"),
        customer_email: row.get("customer_email"),
        status: row.get("status"),
        total_amount: row.get("total_amount"),
        paid_amount: row.get("paid_amount"),
        due_date: row.get("due_date"),
        notes: row.get("notes"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        line_items: vec![],
        payments: vec![],
    }
}

/// Fetch all invoices (no line_items or payments loaded).
pub async fn find_all_invoices(pool: &SqlitePool) -> AppResult<Vec<Invoice>> {
    let rows = sqlx::query(
        r#"SELECT id, invoice_number, customer_name, customer_email, status,
                  total_amount, paid_amount, due_date, notes, created_at, updated_at
           FROM invoice ORDER BY created_at DESC"#,
    )
    .fetch_all(pool)
    .await
    .unwrap();

    Ok(rows.iter().map(row_to_invoice).collect())
}

/// Find a single invoice by its UUID.
pub async fn find_invoice_by_id(
    pool: &SqlitePool,
    id: String,
) -> AppResult<Option<Invoice>> {
    let row = sqlx::query(
        r#"SELECT id, invoice_number, customer_name, customer_email, status,
                  total_amount, paid_amount, due_date, notes, created_at, updated_at
           FROM invoice WHERE id = ?1"#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .unwrap();

    Ok(row.as_ref().map(row_to_invoice))
}

/// Find invoice by invoice number.
pub async fn find_invoice_by_number(
    pool: &SqlitePool,
    number: String,
) -> AppResult<Option<Invoice>> {
    let row = sqlx::query(
        r#"SELECT id, invoice_number, customer_name, customer_email, status,
                  total_amount, paid_amount, due_date, notes, created_at, updated_at
           FROM invoice WHERE invoice_number = ?1"#,
    )
    .bind(number)
    .fetch_optional(pool)
    .await
    .unwrap();

    Ok(row.as_ref().map(row_to_invoice))
}

/// Search invoices by customer name (case-insensitive LIKE).
pub async fn search_invoices_by_customer(
    pool: &SqlitePool,
    customer_name: String,
) -> AppResult<Vec<Invoice>> {
    let pattern = format!("%{}%", customer_name);
    let rows = sqlx::query(
        r#"SELECT id, invoice_number, customer_name, customer_email, status,
                  total_amount, paid_amount, due_date, notes, created_at, updated_at
           FROM invoice WHERE customer_name LIKE ?1 ORDER BY created_at DESC"#,
    )
    .bind(pattern)
    .fetch_all(pool)
    .await
    .unwrap();

    Ok(rows.iter().map(row_to_invoice).collect())
}

/// Find invoices by status.
pub async fn find_invoices_by_status(
    pool: &SqlitePool,
    status: String,
) -> AppResult<Vec<Invoice>> {
    let rows = sqlx::query(
        r#"SELECT id, invoice_number, customer_name, customer_email, status,
                  total_amount, paid_amount, due_date, notes, created_at, updated_at
           FROM invoice WHERE status = ?1 ORDER BY created_at DESC"#,
    )
    .bind(status)
    .fetch_all(pool)
    .await
    .unwrap();

    Ok(rows.iter().map(row_to_invoice).collect())
}

/// Update mutable fields of an invoice.
pub async fn update_invoice_row(
    pool: &SqlitePool,
    id: String,
    req: UpdateInvoiceRequest,
    new_status: String,
    total_amount: f64,
    paid_amount: f64,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let customer_name = req.customer_name.unwrap_or_default();
    let customer_email = req.customer_email.unwrap_or_default();

    sqlx::query(
        r#"UPDATE invoice
           SET customer_name = ?1, customer_email = ?2, status = ?3,
               total_amount = ?4, paid_amount = ?5, due_date = ?6, notes = ?7,
               updated_at = ?8
           WHERE id = ?9"#,
    )
    .bind(customer_name)
    .bind(customer_email)
    .bind(new_status)
    .bind(total_amount)
    .bind(paid_amount)
    .bind(req.due_date)
    .bind(req.notes)
    .bind(now)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();

    Ok(())
}

/// Delete an invoice by ID.
pub async fn delete_invoice_row(
    pool: &SqlitePool,
    id: String,
) -> AppResult<()> {
    sqlx::query("DELETE FROM invoice WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();

    Ok(())
}

/// Update invoice financial totals and status only.
pub async fn update_invoice_totals(
    pool: &SqlitePool,
    id: String,
    status: String,
    total_amount: f64,
    paid_amount: f64,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"UPDATE invoice SET status = ?1, total_amount = ?2, paid_amount = ?3, updated_at = ?4
           WHERE id = ?5"#,
    )
    .bind(status)
    .bind(total_amount)
    .bind(paid_amount)
    .bind(now)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();

    Ok(())
}
