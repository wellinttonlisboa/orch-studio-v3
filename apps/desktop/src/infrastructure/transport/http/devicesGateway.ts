import type { DevicesGateway } from "@/application/ports/devicesGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { DeviceRecordDto, PairingChallengeDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJsonBody,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapDeviceRecord,
  mapPairingChallenge,
} from "@/infrastructure/transport/mappers/devicesMapper";

export function createHttpDevicesGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): DevicesGateway {
  return {
    kind,
    async createPairingCode() {
      const dto = await postJson<PairingChallengeDto>(
        apiUrl("/api/devices/pair/start", baseUrl),
        {},
      );
      return mapPairingChallenge(dto);
    },
    async listDevices() {
      const dto = await getJson<DeviceRecordDto[]>(apiUrl("/api/devices", baseUrl));
      return dto.map(mapDeviceRecord);
    },
    async revokeDevice(deviceId) {
      const dto = await deleteJsonBody<DeviceRecordDto>(
        apiUrl(`/api/devices/${encodeURIComponent(deviceId)}`, baseUrl),
      );
      return mapDeviceRecord(dto);
    },
  };
}
