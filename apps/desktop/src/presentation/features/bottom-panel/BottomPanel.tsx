import { Columns2, Maximize2, Minimize2, Minus, Square } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { useRunProjectAction } from "@/application/useCases/projectAction/useRunProjectAction";
import { useCloseTerminal } from "@/application/useCases/terminal/useCloseTerminal";
import { useStopProgram } from "@/application/useCases/terminal/useStopProgram";
import { type Terminal, terminalFolder, terminalTitle } from "@/domain/terminal/terminal";
import { Button } from "@/presentation/components/ui/button";
import { PanelTab } from "@/presentation/components/ui/panel-tab";
import { ResizeHandle } from "@/presentation/components/ui/resize-handle";
import { Spinner } from "@/presentation/components/ui/spinner";
import { activeBottomTab } from "@/presentation/features/bottom-panel/activeBottomTab";
import { useBottomPanel } from "@/presentation/features/bottom-panel/bottomPanelContext";
import { CloseTerminalDialog } from "@/presentation/features/bottom-panel/CloseTerminalDialog";
import { EndedTerminal } from "@/presentation/features/bottom-panel/EndedTerminal";
import { NewTerminalMenu } from "@/presentation/features/bottom-panel/NewTerminalMenu";
import { TerminalScreen } from "@/presentation/features/bottom-panel/TerminalScreen";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { cn } from "@/presentation/lib/cn";
import { useWorkbenchStore } from "@/stores/workbenchStore";

const MIN_HEIGHT = 120;
const LEFT_FOR_THE_PAGE = 220;

/** The terminals of the computer and the views of the page, above the status bar. */
export function BottomPanel() {
  const { t } = useTranslation();
  const body = useId();
  const { page, setBody } = useBottomPanel();
  const { terminals, places, opening, open } = useBottomTerminals();
  const close = useCloseTerminal();
  const stop = useStopProgram();
  const rerun = useRunProjectAction();
  const [closing, setClosing] = useState<Terminal | null>(null);
  const layout = useWorkbenchStore();
  const { bottomOpen, bottomFull, bottomHeight, split, showBottom, setSplit } = layout;

  const active = activeBottomTab(
    layout.bottomTab,
    terminals.map((own) => own.id),
    page ? { ids: page.tabs.map((tab) => tab.id), first: page.first } : null,
  );
  const shown = active?.type === "terminal" ? active.id : null;
  const pair = split && shown && split.includes(shown) ? split : null;
  const screens = (pair ?? [shown])
    .map((id) => terminals.find((own) => own.id === id))
    .filter((own) => own !== undefined);

  // A person who typed `exit` is done with it.
  const { mutate: forget } = close;
  const left = terminals.find((own) => own.ended && own.exitCode === 0)?.id;
  useEffect(() => {
    if (left) {
      forget(left);
    }
  }, [forget, left]);

  if (!bottomOpen || active === null) {
    return null;
  }

  const ask = (terminal: Terminal) =>
    terminal.program ? setClosing(terminal) : close.mutate(terminal.id);
  // The place stays, but the shell that ended does not come back.
  const again = (own: Terminal) => {
    if (own.action && own.place.type !== "home") {
      const { projectId } = own.place;
      rerun.mutate(
        { projectId, actionId: own.action.id, place: own.place },
        { onSuccess: ({ id }) => showBottom({ type: "terminal", id }) },
      );
    } else {
      close.mutate(own.id);
      open(own.place);
    }
  };
  const working = terminals.find((own) => own.id === shown && own.action && own.program);
  const divide = () => {
    const other = terminals.findLast((own) => own.id !== shown);
    if (pair) {
      setSplit(null);
    } else if (shown && other) {
      setSplit([shown, other.id]);
    }
  };

  return (
    <section
      aria-label={t("bottomPanel.label")}
      className={cn(
        "relative flex shrink-0 flex-col border-t border-border-hairline bg-surface-docked",
        bottomFull && "min-h-0 flex-1",
      )}
      style={bottomFull ? undefined : { height: bottomHeight, maxHeight: "75vh" }}
      data-full={bottomFull || undefined}
      data-testid="bottom-panel"
    >
      {bottomFull ? null : (
        <ResizeHandle
          edge="top"
          label={t("bottomPanel.resize")}
          size={bottomHeight}
          min={MIN_HEIGHT}
          max={() => window.innerHeight - LEFT_FOR_THE_PAGE}
          onResize={layout.setBottomHeight}
        />
      )}
      <div className="flex h-[35px] shrink-0 items-center border-b border-border-hairline pr-2 pl-1">
        <div className="flex h-full min-w-0 items-center overflow-x-auto overflow-y-hidden">
          {/* The tabs of both kinds are one list, with the button for a new one between them. */}
          <div role="tablist" aria-label={t("bottomPanel.label")} className="flex h-full">
            {terminals.map((own) => (
              <PanelTab
                key={own.id}
                label={terminalTitle(own)}
                detail={terminalFolder(own)}
                mark={
                  own.program ? (
                    <span className="size-[7px] rounded-full bg-status-emerald" aria-hidden />
                  ) : null
                }
                active={own.id === shown}
                controls={body}
                close={{
                  label: t("terminal.close", { name: terminalTitle(own) }),
                  onClose: () => ask(own),
                }}
                testId="terminal-tab"
                onPick={() => showBottom({ type: "terminal", id: own.id })}
              />
            ))}
            {page?.tabs.map((tab, place) => (
              <span
                key={tab.id}
                role="presentation"
                className={cn(
                  "flex h-full items-center",
                  place === 0 && terminals.length > 0 && "border-l border-border-subtle",
                )}
              >
                <PanelTab
                  label={tab.label}
                  detail={tab.count}
                  mark={tab.working ? <Spinner /> : null}
                  active={active.type === "page" && active.id === tab.id}
                  controls={body}
                  testId={`bottom-tab-${tab.id}`}
                  onPick={() => showBottom({ type: "page", id: tab.id })}
                />
              </span>
            ))}
          </div>
        </div>
        <span className="flex-1" />
        {working ? (
          <Button
            size="xs"
            variant="outline"
            className="mr-1.5 h-6"
            disabled={stop.isPending}
            aria-label={t("actions.stopOf", { name: terminalTitle(working) })}
            data-testid="stop-action"
            onClick={() => stop.mutate(working.id)}
          >
            <Square aria-hidden />
            {t("actions.stop")}
          </Button>
        ) : null}
        <NewTerminalMenu places={places} busy={opening} onOpen={open} />
        <Button
          size="icon-xs"
          variant="ghost"
          disabled={!pair && (shown === null || terminals.length < 2)}
          aria-pressed={pair !== null}
          aria-label={t("bottomPanel.split")}
          title={t("bottomPanel.split")}
          onClick={divide}
        >
          <Columns2 aria-hidden />
        </Button>
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={t(bottomFull ? "bottomPanel.restore" : "bottomPanel.fill")}
          title={t(bottomFull ? "bottomPanel.restore" : "bottomPanel.fill")}
          onClick={() => layout.setBottomFull(!bottomFull)}
        >
          {bottomFull ? <Minimize2 aria-hidden /> : <Maximize2 aria-hidden />}
        </Button>
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={t("bottomPanel.hide")}
          title={t("bottomPanel.hide")}
          onClick={() => layout.setBottomOpen(false)}
        >
          <Minus aria-hidden />
        </Button>
      </div>
      <div id={body} role="tabpanel" className="flex min-h-0 flex-1">
        {screens.map((own, place) => (
          <div
            key={own.id}
            className={cn(
              "flex min-w-0 flex-1 flex-col",
              place > 0 && "border-l border-border-hairline",
            )}
          >
            <TerminalScreen
              terminalId={own.id}
              title={terminalTitle(own)}
              focused={own.id === shown}
            />
            {own.ended && own.exitCode !== 0 ? (
              <EndedTerminal
                terminal={own}
                busy={opening || close.isPending || rerun.isPending}
                onAgain={() => again(own)}
                onClose={() => close.mutate(own.id)}
              />
            ) : null}
          </div>
        ))}
        {active.type === "page" ? (
          <div ref={setBody} className="min-h-0 min-w-0 flex-1 overflow-auto px-3.5 py-2.5" />
        ) : null}
      </div>
      <CloseTerminalDialog
        terminal={closing}
        onCancel={() => setClosing(null)}
        onClose={(id) => {
          close.mutate(id);
          setClosing(null);
        }}
      />
    </section>
  );
}
