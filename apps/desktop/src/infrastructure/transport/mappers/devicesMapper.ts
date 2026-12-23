import type { DeviceRecord } from "@/domain/devices/deviceRecord";
import type { PairingChallenge } from "@/domain/devices/pairingChallenge";
import type { DeviceRecordDto, PairingChallengeDto } from "@/infrastructure/generated/bindings";

export function mapPairingChallenge(dto: PairingChallengeDto): PairingChallenge {
  return {
    code: dto.code,
    expiresAtUnixMs: dto.expires_at_unix_ms,
  };
}

export function mapDeviceRecord(dto: DeviceRecordDto): DeviceRecord {
  return {
    id: dto.id,
    name: dto.name,
    platform: dto.platform,
    createdAtUnixMs: dto.created_at_unix_ms,
    lastSeenAtUnixMs: dto.last_seen_at_unix_ms ?? null,
    revokedAtUnixMs: dto.revoked_at_unix_ms ?? null,
  };
}
