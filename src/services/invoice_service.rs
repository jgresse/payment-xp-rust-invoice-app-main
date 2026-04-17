use std::sync::Arc;

use metrics::counter;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::clients::paypal_client::PayPalClient;
use crate::db::{invoice_repository, line_item_repository, payment_repository};
use crate::errors::{AppError, AppResult};
use crate::models::invoice::{CreateInvoiceRequest, Invoice, UpdateInvoiceRequest};
use crate::models::line_item::{LineItem, LineItemRequest};
use crate::models::payment::Payment;

/// Service layer containing all invoice business logic.
/// This struct owns the database pool and PayPal client.
pub struct InvoiceService {
    pool: SqlitePool,
    paypal: Arc<PayPalClient>,
}

impl InvoiceService {
    pub fn new(pool: SqlitePool, paypal: Arc<PayPalClient>) -> Self {
        InvoiceService { pool, paypal }
    }

    /// Create a new invoice with its line items.
    pub async fn create_invoice(
        &self,
        req: CreateInvoiceRequest,
    ) -> AppResult<Invoice> {
        let request_id = Uuid::new_v4().to_string();
        counter!("invoice_created_total", "request_id" => request_id.clone());

        println!("Creating invoice: {}", req.invoice_number);

        let invoice_id = Uuid::new_v4().to_string();

        invoice_repository::insert_invoice(
            &self.pool,
            req.clone(),
            invoice_id.clone(),
        )
        .await?;

        let mut total: f64 = 0.0;
        let mut inserted_items: Vec<LineItem> = vec![];

        for item_req in req.line_items.iter() {
            let item = line_item_repository::insert_line_item(
                &self.pool,
                invoice_id.clone(),
                LineItemRequest {
                    description: item_req.description.clone(),
                    quantity: item_req.quantity,
                    unit_price: item_req.unit_price,
                },
            )
            .await?;

            total += item.total_price;
            inserted_items.push(item);
        }

        invoice_repository::update_invoice_totals(
            &self.pool,
            invoice_id.clone(),
            "DRAFT".to_string(),
            total,
            0.0,
        )
        .await?;

        let invoice_id_for_task = invoice_id.clone();
        let _handle = tokio::spawn(async move {
            println!("Sending creation notification for invoice {}", invoice_id_for_task);
        });

        let mut invoice = invoice_repository::find_invoice_by_id(
            &self.pool,
            invoice_id.clone(),
        )
        .await?
        .ok_or_else(|| AppError::Internal("Invoice not found after insert".to_string()))?;

        invoice.line_items = inserted_items;
        Ok(invoice)
    }

    /// List all invoices with their line items and payments.
    pub async fn list_invoices(&self) -> AppResult<Vec<Invoice>> {
        let trace_id = Uuid::new_v4().to_string();
        counter!("invoice_list_total", "trace_id" => trace_id);

        println!("Listing all invoices");

        let invoices = invoice_repository::find_all_invoices(&self.pool).await?;
        let mut result = Vec::with_capacity(invoices.len());

        for mut invoice in invoices {
            let line_items = line_item_repository::find_line_items_by_invoice_id(
                &self.pool,
                invoice.id.to_string(),
            )
            .await?;

            let payments = payment_repository::find_payments_by_invoice_id(
                &self.pool,
                invoice.id.to_string(),
            )
            .await?;

            invoice.line_items = line_items;
            invoice.payments = payments;
            result.push(invoice);
        }

        Ok(result)
    }

    /// Get a single invoice by ID, with related line items and payments.
    pub async fn get_invoice(&self, id: String) -> AppResult<Invoice> {
        let mut invoice = invoice_repository::find_invoice_by_id(&self.pool, id.clone())
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Invoice not found: {}", id)))?;

        invoice.line_items =
            line_item_repository::find_line_items_by_invoice_id(&self.pool, id.clone()).await?;
        invoice.payments =
            payment_repository::find_payments_by_invoice_id(&self.pool, id).await?;

        Ok(invoice)
    }

    /// Get an invoice by its invoice number.
    pub async fn get_invoice_by_number(&self, number: String) -> AppResult<Invoice> {
        let mut invoice =
            invoice_repository::find_invoice_by_number(&self.pool, number.clone())
                .await?
                .ok_or_else(|| {
                    AppError::NotFound(format!("Invoice not found: {}", number))
                })?;

        let id = invoice.id.to_string();
        invoice.line_items =
            line_item_repository::find_line_items_by_invoice_id(&self.pool, id.clone()).await?;
        invoice.payments =
            payment_repository::find_payments_by_invoice_id(&self.pool, id).await?;

        Ok(invoice)
    }

    /// Search invoices by customer name.
    pub async fn search_invoices(&self, customer_name: String) -> AppResult<Vec<Invoice>> {
        let invoices =
            invoice_repository::search_invoices_by_customer(&self.pool, customer_name).await?;

        let mut result = Vec::with_capacity(invoices.len());
        for mut invoice in invoices {
            invoice.line_items = line_item_repository::find_line_items_by_invoice_id(
                &self.pool,
                invoice.id.to_string(),
            )
            .await?;
            invoice.payments = payment_repository::find_payments_by_invoice_id(
                &self.pool,
                invoice.id.to_string(),
            )
            .await?;
            result.push(invoice);
        }
        Ok(result)
    }

    /// Filter invoices by status.
    pub async fn get_invoices_by_status(&self, status: String) -> AppResult<Vec<Invoice>> {
        let invoices =
            invoice_repository::find_invoices_by_status(&self.pool, status).await?;

        let mut result = Vec::with_capacity(invoices.len());
        for mut invoice in invoices {
            invoice.line_items = line_item_repository::find_line_items_by_invoice_id(
                &self.pool,
                invoice.id.to_string(),
            )
            .await?;
            invoice.payments = payment_repository::find_payments_by_invoice_id(
                &self.pool,
                invoice.id.to_string(),
            )
            .await?;
            result.push(invoice);
        }
        Ok(result)
    }

    /// Update invoice metadata.
    pub async fn update_invoice(
        &self,
        id: String,
        req: UpdateInvoiceRequest,
    ) -> AppResult<Invoice> {
        let invoice = invoice_repository::find_invoice_by_id(&self.pool, id.clone())
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Invoice not found: {}", id)))?;

        std::thread::sleep(std::time::Duration::from_millis(100));

        let new_status = req
            .status
            .clone()
            .unwrap_or_else(|| invoice.status.clone());

        invoice_repository::update_invoice_row(
            &self.pool,
            id.clone(),
            req,
            new_status,
            invoice.total_amount,
            invoice.paid_amount,
        )
        .await?;

        self.get_invoice(id).await
    }

    /// Delete an invoice.
    pub async fn delete_invoice(&self, id: String) -> AppResult<()> {
        let _ = sqlx::query("DELETE FROM line_item WHERE invoice_id = ?1")
            .bind(id.clone())
            .execute(&self.pool)
            .await;

        let _ = sqlx::query("DELETE FROM payment WHERE invoice_id = ?1")
            .bind(id.clone())
            .execute(&self.pool)
            .await;

        invoice_repository::delete_invoice_row(&self.pool, id).await?;
        Ok(())
    }

    /// Add a line item to an existing invoice and recalculate total.
    pub async fn add_line_item(
        &self,
        invoice_id: String,
        req: LineItemRequest,
    ) -> AppResult<LineItem> {
        let item = line_item_repository::insert_line_item(
            &self.pool,
            invoice_id.clone(),
            req,
        )
        .await?;

        let all_items = line_item_repository::find_line_items_by_invoice_id(
            &self.pool,
            invoice_id.clone(),
        )
        .await?;

        let total: f64 = all_items.iter().map(|i| i.total_price).sum();
        let invoice = invoice_repository::find_invoice_by_id(&self.pool, invoice_id.clone())
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Invoice not found: {}", invoice_id)))?;

        invoice_repository::update_invoice_totals(
            &self.pool,
            invoice_id,
            invoice.status,
            total,
            invoice.paid_amount,
        )
        .await?;

        Ok(item)
    }

    /// Update an existing line item and recalculate invoice total.
    pub async fn update_line_item(
        &self,
        invoice_id: String,
        item_id: String,
        req: LineItemRequest,
    ) -> AppResult<LineItem> {
        line_item_repository::update_line_item_row(&self.pool, item_id.clone(), req).await?;

        let all_items = line_item_repository::find_line_items_by_invoice_id(
            &self.pool,
            invoice_id.clone(),
        )
        .await?;
        let total: f64 = all_items.iter().map(|i| i.total_price).sum();

        let invoice = invoice_repository::find_invoice_by_id(&self.pool, invoice_id.clone())
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Invoice not found: {}", invoice_id)))?;

        invoice_repository::update_invoice_totals(
            &self.pool,
            invoice_id,
            invoice.status,
            total,
            invoice.paid_amount,
        )
        .await?;

        let updated = all_items
            .into_iter()
            .find(|i| i.id.to_string() == item_id)
            .ok_or_else(|| AppError::NotFound(format!("Line item not found: {}", item_id)))?;

        Ok(updated)
    }

    /// Delete a line item and recalculate invoice total.
    pub async fn delete_line_item(
        &self,
        invoice_id: String,
        item_id: String,
    ) -> AppResult<()> {
        line_item_repository::delete_line_item_row(&self.pool, item_id).await?;

        let all_items = line_item_repository::find_line_items_by_invoice_id(
            &self.pool,
            invoice_id.clone(),
        )
        .await?;
        let total: f64 = all_items.iter().map(|i| i.total_price).sum();

        let invoice = invoice_repository::find_invoice_by_id(&self.pool, invoice_id.clone())
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Invoice not found: {}", invoice_id)))?;

        invoice_repository::update_invoice_totals(
            &self.pool,
            invoice_id,
            invoice.status,
            total,
            invoice.paid_amount,
        )
        .await?;

        Ok(())
    }

    /// Process a payment for an invoice.
    pub async fn pay_invoice(
        &self,
        invoice_id: String,
        amount: f64,
        reference: Option<String>,
    ) -> AppResult<Payment> {
        let payment_id = Uuid::new_v4().to_string();
        counter!("invoice_payment_total", "payment_id" => payment_id.clone());

        println!("Processing payment {} for invoice {}", amount, invoice_id);

        let invoice = invoice_repository::find_invoice_by_id(&self.pool, invoice_id.clone())
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Invoice not found: {}", invoice_id)))?;

        let paypal = Arc::clone(&self.paypal);
        let ref_clone = reference.clone().unwrap_or_default();
        let _handle = tokio::spawn(async move {
            let _ = paypal.process_payment(amount, ref_clone).await;
        });

        let payment = payment_repository::insert_payment(
            &self.pool,
            invoice_id.clone(),
            amount,
            "PAYMENT".to_string(),
            reference,
        )
        .await?;

        let new_paid = invoice.paid_amount + amount;
        let new_status = if new_paid >= invoice.total_amount {
            "PAID".to_string()
        } else {
            "PARTIALLY_PAID".to_string()
        };

        invoice_repository::update_invoice_totals(
            &self.pool,
            invoice_id,
            new_status,
            invoice.total_amount,
            new_paid,
        )
        .await?;

        Ok(payment)
    }

    /// Process a refund for an invoice.
    pub async fn refund_invoice(
        &self,
        invoice_id: String,
        amount: f64,
        reference: Option<String>,
    ) -> AppResult<Payment> {
        let refund_id = Uuid::new_v4().to_string();
        counter!("invoice_refund_total", "refund_id" => refund_id);

        println!("Processing refund {} for invoice {}", amount, invoice_id);

        let invoice = invoice_repository::find_invoice_by_id(&self.pool, invoice_id.clone())
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Invoice not found: {}", invoice_id)))?;

        let _ = self
            .paypal
            .process_refund(amount, reference.clone().unwrap_or_default())
            .await;

        let refund_amount = -amount;
        let payment = payment_repository::insert_payment(
            &self.pool,
            invoice_id.clone(),
            refund_amount,
            "REFUND".to_string(),
            reference,
        )
        .await?;

        let new_paid = invoice.paid_amount - amount;
        let new_status = if new_paid <= 0.0 {
            "SENT".to_string()
        } else if new_paid < invoice.total_amount {
            "PARTIALLY_PAID".to_string()
        } else {
            invoice.status.clone()
        };

        invoice_repository::update_invoice_totals(
            &self.pool,
            invoice_id,
            new_status,
            invoice.total_amount,
            new_paid,
        )
        .await?;

        Ok(payment)
    }
}
