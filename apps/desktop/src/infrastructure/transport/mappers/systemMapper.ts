import type { SystemHealth } from "@/domain/system/health";
import type { SystemHealthDto } from "@/infrastructure/generated/bindings";

export function mapSystemHealth(dto: SystemHealthDto): SystemHealth {
  return {
    version: dto.version,
    status: dto.status,
    checkedAt: dto.checked_at,
  };
}
