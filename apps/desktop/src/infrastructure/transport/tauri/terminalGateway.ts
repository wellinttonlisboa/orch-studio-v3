import type { TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import { appEvents, commands } from "@/infrastructure/generated/bindings";
import { mapTerminalSession } from "@/infrastructure/transport/mappers/terminalMapper";

export function createTauriTerminalGateway(kind: TransportKind): TerminalGateway {
  return {
    kind,
    async startSession(input) {
      const dto = await commands.startTerminalSession({
        project_id: input.projectId,
        agent_slug: input.agentSlug ?? null,
      });
      return mapTerminalSession(dto);
    },
    async writeInput(sessionId, data) {
      await commands.writeTerminalInput({ session_id: sessionId, data });
    },
    async resize(sessionId, rows, cols) {
      await commands.resizeTerminal({ session_id: sessionId, rows, cols });
    },
    async stop(sessionId) {
      await commands.stopTerminalSession({ session_id: sessionId });
    },
    subscribeOutput(sessionId, onChunk) {
      let disposed = false;
      const unlistenPromise = appEvents.terminalOutput.listen((event) => {
        if (disposed) {
          return;
        }
        if (event.payload.session_id !== sessionId) {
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
