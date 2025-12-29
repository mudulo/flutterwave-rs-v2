use crate::error::FlutterwaveError;
use crate::models::{
    FlutterwavePaymentRequest, FlutterwavePaymentResponse, FlutterwaveVerificationResponse,
};
use std::env;

/// Flutterwave API client for payment operations
pub struct FlutterwaveClient {
    http_client: reqwest::Client,
    secret_key: String,
    public_key: String,
    base_url: String,
}

impl FlutterwaveClient {
    /// Create a new Flutterwave client with explicit credentials
    ///
    /// # Arguments
    ///
    /// * `secret_key` - Flutterwave secret key
    /// * `public_key` - Flutterwave public key
    ///
    /// # Example
    ///
    /// ```no_run
    /// use flutterwave_rs_v2::FlutterwaveClient;
    ///
    /// let client = FlutterwaveClient::new(
    ///     "FLWSECK_TEST-...".to_string(),
    ///     "FLWPUBK_TEST-...".to_string()
    /// ).unwrap();
    /// ```
    pub fn new(secret_key: String, public_key: String) -> Result<Self, FlutterwaveError> {
        Ok(Self {
            http_client: reqwest::Client::new(),
            secret_key,
            public_key,
            base_url: "https://api.flutterwave.com/v3".to_string(),
        })
    }

    /// Create a new Flutterwave client from environment variables
    ///
    /// Reads credentials from:
    /// - `FLUTTERWAVE_SECRET_KEY`
    /// - `FLUTTERWAVE_PUBLIC_KEY`
    ///
    /// # Example
    ///
    /// ```no_run
    /// use flutterwave_rs_v2::FlutterwaveClient;
    ///
    /// let client = FlutterwaveClient::from_env().unwrap();
    /// ```
    pub fn from_env() -> Result<Self, FlutterwaveError> {
        let secret_key = env::var("FLUTTERWAVE_SECRET_KEY")?;
        let public_key = env::var("FLUTTERWAVE_PUBLIC_KEY")?;

        Self::new(secret_key, public_key)
    }

    /// Initiate a payment transaction
    ///
    /// # Arguments
    ///
    /// * `request` - Payment request details
    ///
    /// # Returns
    ///
    /// Payment response containing the payment link
    ///
    /// # Example
    ///
    /// ```no_run
    /// use flutterwave_rs_v2::{FlutterwaveClient, FlutterwavePaymentRequest, FlutterwaveCustomer, FlutterwaveCustomizations};
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FlutterwaveClient::from_env()?;
    ///
    /// let request = FlutterwavePaymentRequest {
    ///     tx_ref: "unique-tx-ref".to_string(),
    ///     amount: "10000".to_string(),
    ///     currency: "UGX".to_string(),
    ///     redirect_url: "https://yourapp.com/verify".to_string(),
    ///     customer: FlutterwaveCustomer {
    ///         email: "user@example.com".to_string(),
    ///         phonenumber: "+256700000000".to_string(),
    ///         name: "John Doe".to_string(),
    ///     },
    ///     customizations: FlutterwaveCustomizations {
    ///         title: "Payment".to_string(),
    ///         description: "Test payment".to_string(),
    ///         logo: "https://yourapp.com/logo.png".to_string(),
    ///     },
    ///     payment_options: "card,mobilemoney,ussd".to_string(),
    /// };
    ///
    /// let response = client.initiate_payment(request).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn initiate_payment(
        &self,
        request: FlutterwavePaymentRequest,
    ) -> Result<FlutterwavePaymentResponse, FlutterwaveError> {
        let url = format!("{}/payments", self.base_url);

        let response = self
            .http_client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.secret_key))
            .json(&request)
            .send()
            .await?;

        let payment_response: FlutterwavePaymentResponse = response.json().await?;

        Ok(payment_response)
    }

    /// Verify a transaction
    ///
    /// # Arguments
    ///
    /// * `transaction_id` - The transaction ID to verify
    ///
    /// # Returns
    ///
    /// Verification response containing transaction details
    ///
    /// # Example
    ///
    /// ```no_run
    /// use flutterwave_rs_v2::FlutterwaveClient;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FlutterwaveClient::from_env()?;
    /// let verification = client.verify_transaction("123456").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn verify_transaction(
        &self,
        transaction_id: &str,
    ) -> Result<FlutterwaveVerificationResponse, FlutterwaveError> {
        let url = format!("{}/transactions/{}/verify", self.base_url, transaction_id);

        let response = self
            .http_client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.secret_key))
            .send()
            .await?;

        let verification: FlutterwaveVerificationResponse = response.json().await?;

        Ok(verification)
    }
}
