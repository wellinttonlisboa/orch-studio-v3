import type { TerminalSession } from "@/domain/terminal/terminalSession";
import type { TerminalSessionDto } from "@/infrastructure/generated/bindings";

export function mapTerminalSession(dto: TerminalSessionDto): TerminalSession {
  return {
    id: dto.id,
    agentSlug: dto.agent_slug ?? null,
    state: dto.state,
  };
}
