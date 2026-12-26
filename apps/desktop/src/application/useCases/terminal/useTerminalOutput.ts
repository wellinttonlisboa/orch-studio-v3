import { useEffect, useRef } from "react";
import { useGateways } from "@/application/gateways";

/** Subscribes to PTY output for a session through the terminal gateway port. */
export function useTerminalOutput(sessionId: string | null, onChunk: (data: string) => void) {
  const { terminal } = useGateways();
  const onChunkRef = useRef(onChunk);
  onChunkRef.current = onChunk;

  useEffect(() => {
    if (!sessionId) {
      return;
    }
    return terminal.subscribeOutput(sessionId, (chunk) => {
      onChunkRef.current(chunk);
    });
  }, [sessionId, terminal]);
}
