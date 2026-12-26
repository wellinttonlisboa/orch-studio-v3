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
        if let PortError::Refused { code, subject } = &self.0 {
            let body = serde_json::json!({ "code": code, "subject": subject });
            return (axum::http::StatusCode::CONFLICT, axum::Json(body)).into_response();
        }
        let status = match &self.0 {
            PortError::Validation(_) => axum::http::StatusCode::BAD_REQUEST,
            PortError::NotFound(_) => axum::http::StatusCode::NOT_FOUND,
            PortError::Unauthorized(_) => axum::http::StatusCode::UNAUTHORIZED,
            _ => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = serde_json::json!({
            "error": self.0.to_string(),
            "code": "port_error"
        });
        (status, axum::Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::response::IntoResponse;
    use orch_application::shared::ports::PortError;

    use super::ApiError;

    fn status_for(err: PortError) -> axum::http::StatusCode {
        ApiError(err).into_response().status()
    }

    #[test]
    fn maps_not_found_to_404() {
        assert_eq!(
            status_for(PortError::NotFound("skill not found".into())),
            axum::http::StatusCode::NOT_FOUND
        );
    }

    #[test]
    fn maps_validation_to_400() {
        assert_eq!(
            status_for(PortError::Validation("bad slug".into())),
            axum::http::StatusCode::BAD_REQUEST
        );
    }
}
