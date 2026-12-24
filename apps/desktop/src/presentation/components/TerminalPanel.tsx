import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useResizeTerminal } from "@/application/useCases/terminal/useResizeTerminal";
import { useStartTerminalSession } from "@/application/useCases/terminal/useStartTerminalSession";
import { useStopTerminalSession } from "@/application/useCases/terminal/useStopTerminalSession";
import { useTerminalOutput } from "@/application/useCases/terminal/useTerminalOutput";
import { useWriteTerminalInput } from "@/application/useCases/terminal/useWriteTerminalInput";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useFeatureScope } from "@/application/useCases/useFeatureScope";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";
import "@xterm/xterm/css/xterm.css";

export function TerminalPanel() {
  const { t } = useTranslation();
  const { scope, setScope, activeProjectId, projectLabel, canUseProjectScope } =
    useFeatureScope("terminal");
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
  const [workingDirectory, setWorkingDirectory] = useState("");

  const isGlobal = scope === "global";
  const installedAgents = (agentsQuery.data?.agents ?? []).filter((agent) => agent.installed);
  const canStart = isGlobal ? workingDirectory.trim().length > 0 : Boolean(activeProjectId);

  useEffect(() => {
    sessionIdRef.current = sessionId;
  }, [sessionId]);

  useEffect(() => {
    if (!containerRef.current || termRef.current) {
      return;
    }
    const term = new Terminal({
      cursorBlink: true,
      fontFamily: "var(--font-mono)",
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

  const onTerminalOutput = useCallback((chunk: string) => {
    termRef.current?.write(chunk);
  }, []);

  useTerminalOutput(sessionId, onTerminalOutput);

  const onLaunch = async () => {
    if (!canStart) {
      return;
    }
    if (sessionId) {
      await stopSession.mutateAsync(sessionId);
      setSessionId(null);
      termRef.current?.clear();
    }
    const session = await startSession.mutateAsync({
      projectId: isGlobal ? null : activeProjectId,
      workingDirectory: isGlobal ? workingDirectory.trim() : null,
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
      <div className="flex flex-wrap items-start justify-between gap-4">
        <PanelHeader
          title={t("terminal.section.title")}
          description={t("terminal.section.subtitle")}
        />
        <ScopeSwitcher
          scope={scope}
          onScopeChange={setScope}
          projectLabel={projectLabel}
          data-testid="terminal-scope-switcher"
        />
      </div>
      <div className="flex flex-wrap items-end gap-2">
        {isGlobal ? (
          <div className="min-w-[16rem] flex-1">
            <Label htmlFor="terminal-cwd" className="text-xs font-medium text-muted-foreground">
              {t("terminal.cwd.label")}
            </Label>
            <Input
              id="terminal-cwd"
              data-testid="terminal-cwd-input"
              value={workingDirectory}
              onChange={(event) => setWorkingDirectory(event.target.value)}
              placeholder={t("terminal.cwd.placeholder")}
              aria-label={t("terminal.cwd.label")}
            />
          </div>
        ) : null}
        <div>
          <Label htmlFor="terminal-agent" className="text-xs font-medium text-muted-foreground">
            {t("terminal.agentLabel")}
          </Label>
          <NativeSelect
            id="terminal-agent"
            size="sm"
            className="min-w-[12rem]"
            value={agentSlug}
            onChange={(event) => setAgentSlug(event.target.value)}
          >
            <NativeSelectOption value="">{t("terminal.agentDefault")}</NativeSelectOption>
            {installedAgents.map((agent) => (
              <NativeSelectOption key={agent.kind} value={agent.kind}>
                {agent.displayName}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </div>
        <Button
          animatedIcon="terminal"
          size="sm"
          data-testid="terminal-start"
          onClick={() => void onLaunch()}
          disabled={!canStart || startSession.isPending}
        >
          {sessionId ? t("terminal.restart") : t("terminal.start")}
        </Button>
        {sessionId ? (
          <Button variant="outline" size="sm" onClick={() => void onStop()}>
            {t("terminal.stop")}
          </Button>
        ) : null}
      </div>
      {!isGlobal && !canUseProjectScope ? (
        <p className="text-sm text-text-secondary">{t("terminal.scope.projectRequired")}</p>
      ) : (
        <Card className="min-h-0 flex-1 gap-4 overflow-hidden border-border/50 bg-card px-4 py-4 shadow-sm">
          <section
            ref={containerRef}
            className="h-full min-h-[16rem] overflow-hidden font-mono text-sm"
            aria-label={t("terminal.panelLabel")}
            data-testid="terminal-surface"
          />
        </Card>
      )}
    </div>
  );
}
