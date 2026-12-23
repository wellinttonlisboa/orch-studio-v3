use orch_application::devices::use_cases::{
    CreatePairingCodeHandler, CreatePairingCodeQuery, ListDevicesHandler, ListDevicesQuery,
    RevokeDeviceHandler, RevokeDeviceQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::devices::{DeviceRecordDto, PairingChallengeDto};

use super::devices_cli::DevicesCommands;

pub async fn run(rt: &OrchRuntime, command: DevicesCommands) {
    match command {
        DevicesCommands::Pair { json } => {
            let handler = CreatePairingCodeHandler::new(
                rt.device_registry(),
                rt.device_entropy(),
                rt.clock(),
            );
            match handler.handle(CreatePairingCodeQuery).await {
                Ok(out) => {
                    let dto = PairingChallengeDto::from(out.challenge);
                    if json {
                        println!("{}", serde_json::to_string_pretty(&dto).expect("json"));
                    } else {
                        println!("code={} expires_at={}", dto.code, dto.expires_at_unix_ms);
                    }
                }
                Err(err) => fail(err),
            }
        }
        DevicesCommands::List { json } => {
            let handler = ListDevicesHandler::new(rt.device_registry());
            match handler.handle(ListDevicesQuery).await {
                Ok(out) => {
                    let dtos: Vec<DeviceRecordDto> =
                        out.devices.into_iter().map(Into::into).collect();
                    if json {
                        println!("{}", serde_json::to_string_pretty(&dtos).expect("json"));
                    } else {
                        for device in dtos {
                            println!("{} {} ({})", device.id, device.name, device.platform);
                        }
                    }
                }
                Err(err) => fail(err),
            }
        }
        DevicesCommands::Revoke { device_id, json } => {
            let handler = RevokeDeviceHandler::new(rt.device_registry(), rt.clock());
            match handler.handle(RevokeDeviceQuery { device_id }).await {
                Ok(out) => {
                    let dto = DeviceRecordDto::from(out.device);
                    if json {
                        println!("{}", serde_json::to_string_pretty(&dto).expect("json"));
                    } else {
                        println!("revoked {}", dto.id);
                    }
                }
                Err(err) => fail(err),
            }
        }
    }
}

fn fail(err: orch_application::shared::ports::PortError) -> ! {
    eprintln!("{err}");
    std::process::exit(1);
}
