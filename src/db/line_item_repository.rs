use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::errors::AppResult;
use crate::models::line_item::{LineItem, LineItemRequest};

fn row_to_line_item(row: &sqlx::sqlite::SqliteRow) -> LineItem {
    let id_str: String = row.get("id");
    let inv_id_str: String = row.get("invoice_id");
    LineItem {
        id: Uuid::parse_str(&id_str).unwrap(),
        invoice_id: Uuid::parse_str(&inv_id_str).unwrap(),
        description: row.get("description"),
        quantity: row.get("quantity"),
        unit_price: row.get("unit_price"),
        total_price: row.get("total_price"),
        created_at: row.get("created_at"),
    }
}

/// Insert a single line item.
pub async fn insert_line_item(
    pool: &SqlitePool,
    invoice_id: String,
    req: LineItemRequest,
) -> AppResult<LineItem> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let total_price = req.unit_price * req.quantity as f64;

    sqlx::query(
        r#"INSERT INTO line_item (id, invoice_id, description, quantity, unit_price, total_price, created_at)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"#,
    )
    .bind(id.clone())
    .bind(invoice_id.clone())
    .bind(req.description.clone())
    .bind(req.quantity)
    .bind(req.unit_price)
    .bind(total_price)
    .bind(now.clone())
    .execute(pool)
    .await
    .unwrap();

    let item = LineItem {
        id: Uuid::parse_str(&id).unwrap(),
        invoice_id: Uuid::parse_str(&invoice_id).unwrap(),
        description: req.description,
        quantity: req.quantity,
        unit_price: req.unit_price,
        total_price,
        created_at: now,
    };

    Ok(item)
}

/// Fetch all line items for a given invoice.
pub async fn find_line_items_by_invoice_id(
    pool: &SqlitePool,
    invoice_id: String,
) -> AppResult<Vec<LineItem>> {
    let rows = sqlx::query(
        r#"SELECT id, invoice_id, description, quantity, unit_price, total_price, created_at
           FROM line_item WHERE invoice_id = ?1 ORDER BY created_at ASC"#,
    )
    .bind(invoice_id)
    .fetch_all(pool)
    .await
    .unwrap();

    Ok(rows.iter().map(row_to_line_item).collect())
}

/// Update a line item by ID.
pub async fn update_line_item_row(
    pool: &SqlitePool,
    item_id: String,
    req: LineItemRequest,
) -> AppResult<()> {
    let total_price = req.unit_price * req.quantity as f64;

    sqlx::query(
        r#"UPDATE line_item SET description = ?1, quantity = ?2, unit_price = ?3, total_price = ?4
           WHERE id = ?5"#,
    )
    .bind(req.description)
    .bind(req.quantity)
    .bind(req.unit_price)
    .bind(total_price)
    .bind(item_id)
    .execute(pool)
    .await
    .unwrap();

    Ok(())
}

/// Delete a line item by ID.
pub async fn delete_line_item_row(
    pool: &SqlitePool,
    item_id: String,
) -> AppResult<()> {
    sqlx::query("DELETE FROM line_item WHERE id = ?1")
        .bind(item_id)
        .execute(pool)
        .await
        .unwrap();

    Ok(())
}
