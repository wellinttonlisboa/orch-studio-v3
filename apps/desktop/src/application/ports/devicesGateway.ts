import type { TransportKind } from "@/application/ports/systemGateway";
import type { DeviceRecord } from "@/domain/devices/deviceRecord";
import type { PairingChallenge } from "@/domain/devices/pairingChallenge";

/** Port for paired-device management. */
export interface DevicesGateway {
  readonly kind: TransportKind;
  createPairingCode(): Promise<PairingChallenge>;
  listDevices(): Promise<DeviceRecord[]>;
  revokeDevice(deviceId: string): Promise<DeviceRecord>;
}
