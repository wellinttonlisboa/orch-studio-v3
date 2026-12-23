import { listen } from "@tauri-apps/api/event";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapTerminalSession } from "@/infrastructure/transport/mappers/terminalMapper";

type TerminalOutputPayload = {
  session_id: string;
  data: string;
};

export function createTauriTerminalGateway(kind: TransportKind): TerminalGateway {
  return {
    kind,
    async startSession(input) {
      const dto = await commands.startTerminalSession(input.projectId, input.agentSlug ?? null);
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
      let disposed = false;
      const unlistenPromise = listen<TerminalOutputPayload>("terminal-output", (event) => {
        if (disposed || event.payload.session_id !== sessionId) {
          return;
        }
        onChunk(event.payload.data);
      });
      return () => {
        disposed = true;
        void unlistenPromise.then((unlisten) => unlisten());
      };
    },
  };
}
