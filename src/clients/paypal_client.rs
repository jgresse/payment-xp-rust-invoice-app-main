use serde::{Deserialize, Serialize};

use crate::errors::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize)]
pub struct PayPalPaymentRequest {
    pub amount: f64,
    pub currency: String,
    pub reference: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PayPalPaymentResponse {
    pub transaction_id: String,
    pub status: String,
}

/// PayPal HTTP client.
pub struct PayPalClient {
    client: reqwest::Client,
    base_url: String,
    client_id: String,
    client_secret: String,
}

impl PayPalClient {
    pub fn new(base_url: String, client_id: String, client_secret: String) -> Self {
        let client = reqwest::Client::new();

        PayPalClient {
            client,
            base_url,
            client_id,
            client_secret,
        }
    }

    /// Send a payment request to PayPal.
    pub async fn process_payment(
        &self,
        amount: f64,
        reference: String,
    ) -> AppResult<PayPalPaymentResponse> {
        let req = PayPalPaymentRequest {
            amount,
            currency: "USD".to_string(),
            reference: reference.clone(),
        };

        println!("Sending payment request to PayPal: {:?}", req);

        let url = format!("{}/v1/payments/payment", self.base_url);

        let resp = self
            .client
            .post(&url)
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .json(&req)
            .send()
            .await
            .map_err(|e| AppError::ExternalServiceError(e.to_string()))?;

        if !resp.status().is_success() {
            let status = resp.status();
            println!("PayPal returned error status: {}", status);
            return Err(AppError::ExternalServiceError(format!(
                "PayPal error: {}",
                status
            )));
        }

        let response = resp
            .json::<PayPalPaymentResponse>()
            .await
            .map_err(|e| AppError::ExternalServiceError(e.to_string()))?;

        println!("PayPal payment successful: {:?}", response);
        Ok(response)
    }

    /// Send a refund request to PayPal.
    pub async fn process_refund(
        &self,
        amount: f64,
        reference: String,
    ) -> AppResult<PayPalPaymentResponse> {
        let req = PayPalPaymentRequest {
            amount,
            currency: "USD".to_string(),
            reference,
        };

        println!("Sending refund request to PayPal: {:?}", req);

        let url = format!("{}/v1/payments/refund", self.base_url);

        let resp = self
            .client
            .post(&url)
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .json(&req)
            .send()
            .await
            .map_err(|e| AppError::ExternalServiceError(e.to_string()))?;

        if !resp.status().is_success() {
            println!("PayPal refund error: {}", resp.status());
            return Err(AppError::ExternalServiceError(format!(
                "PayPal refund error: {}",
                resp.status()
            )));
        }

        resp.json::<PayPalPaymentResponse>()
            .await
            .map_err(|e| AppError::ExternalServiceError(e.to_string()))
    }
}
