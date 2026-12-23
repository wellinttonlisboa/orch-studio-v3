//! Device pairing Tauri IPC commands.

use orch_application::devices::use_cases::{
    CompleteDevicePairingHandler, CompleteDevicePairingQuery, CreatePairingCodeHandler,
    CreatePairingCodeQuery, ListDevicesHandler, ListDevicesQuery, RevokeDeviceHandler,
    RevokeDeviceQuery,
};
use orch_contracts::devices::{
    CompleteDevicePairingBody, CompleteDevicePairingResultDto, DeviceRecordDto, PairingChallengeDto,
};

use super::{AppRuntime, CommandError};

/// `POST /api/devices/pair/start` over IPC.
#[tauri::command]
pub async fn create_pairing_code(
    state: tauri::State<'_, AppRuntime>,
) -> Result<PairingChallengeDto, CommandError> {
    let handler = CreatePairingCodeHandler::new(
        state.0.device_registry(),
        state.0.device_entropy(),
        state.0.clock(),
    );
    let out = handler.handle(CreatePairingCodeQuery).await.map_err(CommandError::port)?;
    Ok(PairingChallengeDto::from(out.challenge))
}

/// `POST /api/devices/pair/complete` over IPC.
#[tauri::command]
pub async fn complete_device_pairing(
    state: tauri::State<'_, AppRuntime>,
    body: CompleteDevicePairingBody,
) -> Result<CompleteDevicePairingResultDto, CommandError> {
    let handler = CompleteDevicePairingHandler::new(
        state.0.device_registry(),
        state.0.device_entropy(),
        state.0.bearer_token_hasher(),
        state.0.clock(),
    );
    let out = handler
        .handle(CompleteDevicePairingQuery {
            code: body.code,
            name: body.name,
            platform: body.platform,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(CompleteDevicePairingResultDto {
        device: DeviceRecordDto::from(out.device),
        bearer_token: out.bearer_token,
    })
}

/// `GET /api/devices` over IPC.
#[tauri::command]
pub async fn list_devices(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<DeviceRecordDto>, CommandError> {
    let handler = ListDevicesHandler::new(state.0.device_registry());
    let out = handler.handle(ListDevicesQuery).await.map_err(CommandError::port)?;
    Ok(out.devices.into_iter().map(Into::into).collect())
}

/// `DELETE /api/devices/{device_id}` over IPC.
#[tauri::command]
pub async fn revoke_device(
    state: tauri::State<'_, AppRuntime>,
    device_id: String,
) -> Result<DeviceRecordDto, CommandError> {
    let handler = RevokeDeviceHandler::new(state.0.device_registry(), state.0.clock());
    let out = handler.handle(RevokeDeviceQuery { device_id }).await.map_err(CommandError::port)?;
    Ok(DeviceRecordDto::from(out.device))
}
