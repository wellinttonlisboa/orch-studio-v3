import type { DevicesGateway } from "@/application/ports/devicesGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapDeviceRecord,
  mapPairingChallenge,
} from "@/infrastructure/transport/mappers/devicesMapper";

export function createTauriDevicesGateway(kind: TransportKind): DevicesGateway {
  return {
    kind,
    async createPairingCode() {
      const dto = await commands.createPairingCode();
      return mapPairingChallenge(dto);
    },
    async listDevices() {
      const dto = await commands.listDevices();
      return dto.map(mapDeviceRecord);
    },
    async revokeDevice(deviceId) {
      const dto = await commands.revokeDevice(deviceId);
      return mapDeviceRecord(dto);
    },
  };
}
