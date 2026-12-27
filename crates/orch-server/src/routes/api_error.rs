use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use orch_application::shared::ports::PortError;
use serde_json::json;
use tracing::{debug, error};

/// HTTP mapping for port failures.
#[derive(Debug)]
pub struct ApiError(pub PortError);

impl From<PortError> for ApiError {
    fn from(value: PortError) -> Self {
        Self(value)
    }
}

impl IntoResponse for ApiError {
    /// Answers with a code and never with text: the client says it in the user's language.
    fn into_response(self) -> Response {
        let status = match &self.0 {
            PortError::Refused { .. } => StatusCode::CONFLICT,
            PortError::Validation(_) => StatusCode::BAD_REQUEST,
            PortError::NotFound(_) => StatusCode::NOT_FOUND,
            PortError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if status.is_server_error() {
            error!(error = %self.0, "request failed");
        } else {
            debug!(error = %self.0, "request refused");
        }
        let (code, subject) = self.0.message();
        (status, Json(json!({ "code": code, "subject": subject }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use http_body_util::BodyExt;
    use orch_application::shared::ports::PortError;

    use super::ApiError;

    async fn answer(error: PortError) -> (StatusCode, serde_json::Value) {
        let response = ApiError(error).into_response();
        let status = response.status();
        let body = response.into_body().collect().await.expect("body").to_bytes();
        (status, serde_json::from_slice(&body).expect("json"))
    }

    #[tokio::test]
    async fn a_missing_thing_is_a_404_with_its_code() {
        let (status, body) = answer(PortError::missing("skill.not_found", "review")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, serde_json::json!({ "code": "skill.not_found", "subject": "review" }));
    }

    #[tokio::test]
    async fn technical_details_stay_in_the_log() {
        let (status, body) = answer(PortError::Io("open /home/me/secret: denied".into())).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body, serde_json::json!({ "code": "internal.files", "subject": "" }));
        let (status, body) = answer(PortError::rejected("expected value at line 1")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body, serde_json::json!({ "code": "request.invalid", "subject": "" }));
    }
}
