import { terminalScopeForDisplay } from "@/domain/terminal/terminalApiScope";
import type { TerminalSession } from "@/domain/terminal/terminalSession";
import type { TerminalSessionDto } from "@/infrastructure/generated/bindings";

export function mapTerminalSession(dto: TerminalSessionDto): TerminalSession {
  return {
    id: dto.id,
    title: dto.title ?? dto.id,
    cliProvider: dto.cli_provider ?? "shell",
    scope: terminalScopeForDisplay(dto.scope ?? "generic"),
    projectId: dto.project_id ?? null,
    cardId: dto.card_id ?? null,
    workingDirectory: dto.working_directory ?? "",
    state: dto.state,
    exitCode: dto.exit_code ?? null,
    createdAtUnixMs: dto.created_at_unix_ms ?? 0,
    agentSlug: dto.agent_slug ?? null,
  };
}
