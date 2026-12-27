import type { SystemHealth } from "@/domain/system/health";
import type { TerminalCommand, TerminalCommandState } from "@/domain/system/terminalCommand";
import type { SystemHealthDto, TerminalCommandDto } from "@/infrastructure/generated/bindings";

export function mapSystemHealth(dto: SystemHealthDto): SystemHealth {
  return {
    version: dto.version,
    status: dto.status,
    checkedAt: dto.checked_at,
  };
}

export function mapTerminalCommand(dto: TerminalCommandDto): TerminalCommand {
  return {
    name: dto.name,
    state: dto.state as TerminalCommandState,
    place: dto.place,
    otherProgram: dto.other_program ?? null,
    pathLine: dto.path_line,
    version: dto.version,
  };
}
