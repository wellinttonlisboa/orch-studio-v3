import { FitAddon } from "@xterm/addon-fit";
import { SearchAddon } from "@xterm/addon-search";
import { WebglAddon } from "@xterm/addon-webgl";
import { Terminal } from "@xterm/xterm";
import { useCallback, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useResizeTerminal } from "@/application/useCases/terminal/useResizeTerminal";
import { useTerminalOutput } from "@/application/useCases/terminal/useTerminalOutput";
import { useWriteTerminalInput } from "@/application/useCases/terminal/useWriteTerminalInput";
import { cn } from "@/presentation/lib/cn";
import "@xterm/xterm/css/xterm.css";

type TerminalXtermPaneProps = {
  sessionId: string;
  className?: string;
  testId?: string;
};

function loadOptionalWebglAddon(term: Terminal): void {
  if (import.meta.env.VITE_CODE_STUDIO_TERMINAL_DISABLE_WEBGL === "1") {
    return;
  }
  try {
    const webgl = new WebglAddon();
    webgl.onContextLoss(() => {
      webgl.dispose();
    });
    term.loadAddon(webgl);
  } catch {
    // Headless E2E and software rendering fall back to canvas/DOM.
  }
}

export function TerminalXtermPane({ sessionId, className, testId }: TerminalXtermPaneProps) {
  const { t } = useTranslation();
  const writeInput = useWriteTerminalInput();
  const resizeTerminal = useResizeTerminal();
  const containerRef = useRef<HTMLElement | null>(null);
  const termRef = useRef<Terminal | null>(null);
  const fitRef = useRef<FitAddon | null>(null);
  const searchRef = useRef<SearchAddon | null>(null);
  const sessionIdRef = useRef(sessionId);
  const writeInputRef = useRef(writeInput.mutateAsync);
  const resizeTerminalRef = useRef(resizeTerminal.mutateAsync);

  writeInputRef.current = writeInput.mutateAsync;
  resizeTerminalRef.current = resizeTerminal.mutateAsync;

  useEffect(() => {
    sessionIdRef.current = sessionId;
  }, [sessionId]);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) {
      return;
    }
    const term = new Terminal({
      cursorBlink: true,
      fontFamily: "var(--font-mono)",
      fontSize: 13,
      theme: { background: "transparent" },
    });
    const fit = new FitAddon();
    const search = new SearchAddon();
    term.loadAddon(fit);
    term.loadAddon(search);
    term.open(container);
    loadOptionalWebglAddon(term);
    termRef.current = term;
    fitRef.current = fit;
    searchRef.current = search;

    const scheduleFit = () => {
      window.requestAnimationFrame(() => {
        fit.fit();
        const active = sessionIdRef.current;
        const instance = termRef.current;
        if (active && instance) {
          void resizeTerminalRef.current({
            sessionId: active,
            rows: instance.rows,
            cols: instance.cols,
          });
        }
      });
    };
    scheduleFit();

    term.onData((data) => {
      const active = sessionIdRef.current;
      if (active) {
        void writeInputRef.current({ sessionId: active, data });
      }
    });

    const resizeObserver = new ResizeObserver(() => {
      scheduleFit();
    });
    resizeObserver.observe(container);

    return () => {
      resizeObserver.disconnect();
      term.dispose();
      termRef.current = null;
      fitRef.current = null;
      searchRef.current = null;
    };
  }, []);

  useEffect(() => {
    fitRef.current?.fit();
    const term = termRef.current;
    if (term) {
      void resizeTerminalRef.current({
        sessionId,
        rows: term.rows,
        cols: term.cols,
      });
    }
  }, [sessionId]);

  const onTerminalOutput = useCallback((chunk: string) => {
    termRef.current?.write(chunk);
  }, []);

  useTerminalOutput(sessionId, onTerminalOutput);

  return (
    <section
      ref={containerRef}
      className={cn("flex min-h-[360px] flex-1 overflow-hidden font-mono text-sm", className)}
      aria-label={t("terminal.panelLabel")}
      data-testid={testId ?? "terminal-surface"}
    />
  );
}
