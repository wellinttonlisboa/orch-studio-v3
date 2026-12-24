import type { TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import { commands, events } from "@/infrastructure/generated/bindings";
import { mapTerminalSession } from "@/infrastructure/transport/mappers/terminalMapper";

export function createTauriTerminalGateway(kind: TransportKind): TerminalGateway {
  return {
    kind,
    async listSessions() {
      const dtos = await commands.listTerminalSessions();
      return dtos.map(mapTerminalSession);
    },
    async getSession(sessionId) {
      const dto = await commands.getTerminalSession(sessionId);
      return mapTerminalSession(dto);
    },
    async startSession(input) {
      const dto = await commands.startTerminalSession({
        project_id: input.projectId ?? null,
        working_directory: input.workingDirectory ?? null,
        agent_slug: input.agentSlug ?? null,
        cli_provider: input.cliProvider ?? null,
        title: input.title ?? null,
        scope: input.scope ?? null,
        card_id: input.cardId ?? null,
      });
      return mapTerminalSession(dto);
    },
    async writeInput(sessionId, data) {
      const bytes = Array.from(new TextEncoder().encode(data));
      await commands.writeTerminalInput(sessionId, bytes);
    },
    async resize(sessionId, rows, cols) {
      await commands.resizeTerminal(sessionId, rows, cols);
    },
    async stop(sessionId) {
      await commands.stopTerminalSession(sessionId);
    },
    subscribeOutput(sessionId, onChunk) {
      const unlisten = events.terminalOutput.listen((event) => {
        if (event.payload.session_id !== sessionId) {
          return;
        }
        onChunk(event.payload.data);
      });
      return () => {
        void unlisten.then((fn) => fn());
      };
    },
  };
}
