use orch_application::shared::ports::PortError;

/// HTTP mapping for port failures.
#[derive(Debug)]
pub struct ApiError(pub PortError);

impl From<PortError> for ApiError {
    fn from(value: PortError) -> Self {
        Self(value)
    }
}

impl axum::response::IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match &self.0 {
            PortError::Validation(_) => axum::http::StatusCode::BAD_REQUEST,
            _ => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = serde_json::json!({
            "error": self.0.to_string(),
            "code": "port_error"
        });
        (status, axum::Json(body)).into_response()
    }
}
