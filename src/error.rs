use std::fmt;

/// Error types for Flutterwave API operations
#[derive(Debug)]
pub enum FlutterwaveError {
    /// API returned an error response
    ApiError { status: String, message: String },
    /// Network or HTTP request error
    NetworkError(String),
    /// JSON serialization/deserialization error
    SerializationError(String),
    /// Configuration error (missing env vars, invalid config, etc.)
    ConfigurationError(String),
}

impl fmt::Display for FlutterwaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FlutterwaveError::ApiError { status, message } => {
                write!(f, "Flutterwave API error ({}): {}", status, message)
            }
            FlutterwaveError::NetworkError(msg) => {
                write!(f, "Network error: {}", msg)
            }
            FlutterwaveError::SerializationError(msg) => {
                write!(f, "Serialization error: {}", msg)
            }
            FlutterwaveError::ConfigurationError(msg) => {
                write!(f, "Configuration error: {}", msg)
            }
        }
    }
}

impl std::error::Error for FlutterwaveError {}

// Conversion from reqwest::Error
impl From<reqwest::Error> for FlutterwaveError {
    fn from(err: reqwest::Error) -> Self {
        FlutterwaveError::NetworkError(err.to_string())
    }
}

// Conversion from serde_json::Error
impl From<serde_json::Error> for FlutterwaveError {
    fn from(err: serde_json::Error) -> Self {
        FlutterwaveError::SerializationError(err.to_string())
    }
}

// Conversion from std::env::VarError
impl From<std::env::VarError> for FlutterwaveError {
    fn from(err: std::env::VarError) -> Self {
        FlutterwaveError::ConfigurationError(err.to_string())
    }
}
