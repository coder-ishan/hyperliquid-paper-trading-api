use serde::Serialize;

/// Generic error response matching HL API format.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}
