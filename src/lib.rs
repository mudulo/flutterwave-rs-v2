//! # Flutterwave RS v2
//!
//! Unofficial Rust SDK for the Flutterwave payment API.
//!
//! ## Features
//!
//! - Payment initiation
//! - Transaction verification
//! - Type-safe API interactions
//! - Async/await support
//!
//! ## Usage
//!
//! ```no_run
//! use flutterwave_rs_v2::{
//!     FlutterwaveClient,
//!     FlutterwavePaymentRequest,
//!     FlutterwaveCustomer,
//!     FlutterwaveCustomizations,
//! };
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Initialize client from environment variables
//!     let client = FlutterwaveClient::from_env()?;
//!
//!     // Create payment request
//!     let request = FlutterwavePaymentRequest {
//!         tx_ref: "unique-tx-ref".to_string(),
//!         amount: "10000".to_string(),
//!         currency: "UGX".to_string(),
//!         redirect_url: "https://yourapp.com/verify".to_string(),
//!         customer: FlutterwaveCustomer {
//!             email: "user@example.com".to_string(),
//!             phonenumber: "+256700000000".to_string(),
//!             name: "John Doe".to_string(),
//!         },
//!         customizations: FlutterwaveCustomizations {
//!             title: "Payment".to_string(),
//!             description: "Test payment".to_string(),
//!             logo: "https://yourapp.com/logo.png".to_string(),
//!         },
//!         payment_options: "card,mobilemoney,ussd".to_string(),
//!     };
//!
//!     // Initiate payment
//!     let response = client.initiate_payment(request).await?;
//!     println!("Payment link: {:?}", response.data);
//!
//!     // Verify transaction
//!     let verification = client.verify_transaction("123456").await?;
//!     println!("Transaction status: {:?}", verification.data);
//!
//!     Ok(())
//! }
//! ```

mod client;
mod error;
mod models;

pub use client::FlutterwaveClient;
pub use error::FlutterwaveError;
pub use models::*;
