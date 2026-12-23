import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import {
  useResizeTerminal,
  useStartTerminalSession,
  useStopTerminalSession,
  useWriteTerminalInput,
} from "@/application/useCases/useTerminalSession";
import "@xterm/xterm/css/xterm.css";

export function TerminalPanel() {
  const { t } = useTranslation();
  const { terminal: terminalGateway } = useGateways();
  const { activeProjectId } = useActiveProject();
  const agentsQuery = useDetectedAgents();
  const startSession = useStartTerminalSession();
  const writeInput = useWriteTerminalInput();
  const resizeTerminal = useResizeTerminal();
  const stopSession = useStopTerminalSession();

  const containerRef = useRef<HTMLElement | null>(null);
  const termRef = useRef<Terminal | null>(null);
  const fitRef = useRef<FitAddon | null>(null);
  const sessionIdRef = useRef<string | null>(null);
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [agentSlug, setAgentSlug] = useState<string>("");

  const installedAgents = (agentsQuery.data ?? []).filter((agent) => agent.installed);

  useEffect(() => {
    sessionIdRef.current = sessionId;
  }, [sessionId]);

  useEffect(() => {
    if (!containerRef.current || termRef.current) {
      return;
    }
    const term = new Terminal({
      cursorBlink: true,
      fontFamily: "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace",
      fontSize: 13,
      theme: {
        background: "transparent",
      },
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(containerRef.current);
    fit.fit();
    termRef.current = term;
    fitRef.current = fit;

    term.onData((data) => {
      const active = sessionIdRef.current;
      if (active) {
        void writeInput.mutateAsync({ sessionId: active, data });
      }
    });

    const onResize = () => {
      fit.fit();
      const active = sessionIdRef.current;
      const instance = termRef.current;
      if (active && instance) {
        void resizeTerminal.mutateAsync({
          sessionId: active,
          rows: instance.rows,
          cols: instance.cols,
        });
      }
    };
    window.addEventListener("resize", onResize);

    return () => {
      window.removeEventListener("resize", onResize);
      term.dispose();
      termRef.current = null;
      fitRef.current = null;
    };
  }, [resizeTerminal, writeInput]);

  useEffect(() => {
    if (!sessionId) {
      return;
    }
    const unsub = terminalGateway.subscribeOutput(sessionId, (chunk) => {
      termRef.current?.write(chunk);
    });
    return unsub;
  }, [sessionId, terminalGateway]);

  const onLaunch = async () => {
    if (!activeProjectId) {
      return;
    }
    if (sessionId) {
      await stopSession.mutateAsync(sessionId);
      setSessionId(null);
      termRef.current?.clear();
    }
    const session = await startSession.mutateAsync({
      projectId: activeProjectId,
      agentSlug: agentSlug || null,
    });
    setSessionId(session.id);
    fitRef.current?.fit();
    const term = termRef.current;
    if (term) {
      void resizeTerminal.mutateAsync({
        sessionId: session.id,
        rows: term.rows,
        cols: term.cols,
      });
    }
  };

  const onStop = async () => {
    if (!sessionId) {
      return;
    }
    await stopSession.mutateAsync(sessionId);
    setSessionId(null);
    termRef.current?.clear();
  };

  return (
    <div className="flex h-full min-h-[20rem] flex-col gap-3">
      <div className="flex flex-wrap items-end gap-2">
        <div>
          <label
            className="block text-xs text-[var(--color-text-secondary)]"
            htmlFor="terminal-agent"
          >
            {t("terminal.agentLabel")}
          </label>
          <select
            id="terminal-agent"
            className="rounded border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] px-2 py-1 text-sm"
            value={agentSlug}
            onChange={(event) => setAgentSlug(event.target.value)}
          >
            <option value="">{t("terminal.agentDefault")}</option>
            {installedAgents.map((agent) => (
              <option key={agent.kind} value={agent.kind}>
                {agent.displayName}
              </option>
            ))}
          </select>
        </div>
        <button
          type="button"
          className="rounded bg-[var(--color-accent)] px-3 py-1.5 text-sm text-white disabled:opacity-50"
          onClick={() => void onLaunch()}
          disabled={!activeProjectId || startSession.isPending}
        >
          {sessionId ? t("terminal.restart") : t("terminal.start")}
        </button>
        {sessionId ? (
          <button
            type="button"
            className="rounded border border-[var(--color-border-subtle)] px-3 py-1.5 text-sm"
            onClick={() => void onStop()}
          >
            {t("terminal.stop")}
          </button>
        ) : null}
      </div>
      {!activeProjectId ? (
        <p className="text-sm text-[var(--color-text-secondary)]">{t("projects.noneActive")}</p>
      ) : null}
      <section
        ref={containerRef}
        className="board-surface min-h-0 flex-1 overflow-hidden p-2 font-mono text-sm"
        aria-label={t("terminal.panelLabel")}
      />
    </div>
  );
}
