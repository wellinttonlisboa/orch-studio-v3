use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{delete, get, post};
use orch_application::devices::use_cases::{
    CompleteDevicePairingHandler, CompleteDevicePairingQuery, CreatePairingCodeHandler,
    CreatePairingCodeQuery, ListDevicesHandler, ListDevicesQuery, RevokeDeviceHandler,
    RevokeDeviceQuery,
};
use orch_contracts::devices::{
    CompleteDevicePairingBody, CompleteDevicePairingResultDto, DeviceRecordDto, PairingChallengeDto,
};

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/devices/pair/start", post(pair_start))
        .route("/api/devices/pair/complete", post(pair_complete))
        .route("/api/devices", get(list_devices))
        .route("/api/devices/{device_id}", delete(revoke_device))
}

async fn pair_start(State(state): State<AppState>) -> Result<Json<PairingChallengeDto>, ApiError> {
    let handler = CreatePairingCodeHandler::new(
        state.runtime.device_registry(),
        state.runtime.device_entropy(),
        state.runtime.clock(),
    );
    let out = handler.handle(CreatePairingCodeQuery).await?;
    Ok(Json(PairingChallengeDto::from(out.challenge)))
}

async fn pair_complete(
    State(state): State<AppState>,
    body: Option<Json<CompleteDevicePairingBody>>,
) -> Result<Json<CompleteDevicePairingResultDto>, ApiError> {
    let Json(body) = body.ok_or_else(|| {
        ApiError(orch_application::shared::ports::PortError::invalid(
            "request.missing_field",
            "body",
        ))
    })?;
    let handler = CompleteDevicePairingHandler::new(
        state.runtime.device_registry(),
        state.runtime.device_entropy(),
        state.runtime.bearer_token_hasher(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CompleteDevicePairingQuery {
            code: body.code,
            name: body.name,
            platform: body.platform,
        })
        .await?;
    Ok(Json(CompleteDevicePairingResultDto {
        device: DeviceRecordDto::from(out.device),
        bearer_token: out.bearer_token,
    }))
}

async fn list_devices(
    State(state): State<AppState>,
) -> Result<Json<Vec<DeviceRecordDto>>, ApiError> {
    let handler = ListDevicesHandler::new(state.runtime.device_registry());
    let out = handler.handle(ListDevicesQuery).await?;
    Ok(Json(out.devices.into_iter().map(Into::into).collect()))
}

async fn revoke_device(
    State(state): State<AppState>,
    Path(device_id): Path<String>,
) -> Result<Json<DeviceRecordDto>, ApiError> {
    let handler = RevokeDeviceHandler::new(state.runtime.device_registry(), state.runtime.clock());
    let out = handler.handle(RevokeDeviceQuery { device_id }).await?;
    Ok(Json(DeviceRecordDto::from(out.device)))
}
