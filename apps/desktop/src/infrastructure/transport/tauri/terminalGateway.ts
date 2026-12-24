import type { TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import { commands, events } from "@/infrastructure/generated/bindings";
import { mapTerminalSession } from "@/infrastructure/transport/mappers/terminalMapper";

export function createTauriTerminalGateway(kind: TransportKind): TerminalGateway {
  return {
    kind,
    async startSession(input) {
      const dto = await commands.startTerminalSession(
        input.projectId ?? null,
        input.workingDirectory ?? null,
        input.agentSlug ?? null,
      );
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
