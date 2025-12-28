use serde::{Deserialize, Serialize};

/// Flutterwave payment initiation request
#[derive(Debug, Serialize)]
pub struct FlutterwavePaymentRequest {
    pub tx_ref: String,
    pub amount: String,
    pub currency: String,
    pub redirect_url: String,
    pub customer: FlutterwaveCustomer,
    pub customizations: FlutterwaveCustomizations,
    pub payment_options: String,
}

/// Customer information for payment request
#[derive(Debug, Serialize)]
pub struct FlutterwaveCustomer {
    pub email: String,
    pub phonenumber: String,
    pub name: String,
}

/// Payment customization options
#[derive(Debug, Serialize)]
pub struct FlutterwaveCustomizations {
    pub title: String,
    pub description: String,
    pub logo: String,
}

/// Response from payment initiation
#[derive(Debug, Deserialize)]
pub struct FlutterwavePaymentResponse {
    pub status: String,
    pub message: String,
    pub data: Option<FlutterwavePaymentData>,
}

/// Payment data containing payment link
#[derive(Debug, Deserialize)]
pub struct FlutterwavePaymentData {
    pub link: String,
}

/// Response from transaction verification
#[derive(Debug, Deserialize)]
pub struct FlutterwaveVerificationResponse {
    pub status: String,
    pub message: String,
    pub data: Option<FlutterwaveTransactionData>,
}

/// Transaction data from verification
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FlutterwaveTransactionData {
    pub id: Option<u64>,
    pub tx_ref: String,
    pub flw_ref: Option<String>,
    pub amount: f64,
    pub currency: String,
    pub charged_amount: Option<f64>,
    pub status: String,
    pub payment_type: Option<String>,
    pub customer: Option<FlutterwaveCustomerData>,
}

/// Customer data from transaction verification
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FlutterwaveCustomerData {
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub name: Option<String>,
}
