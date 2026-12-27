import { ChevronDown, ChevronUp } from "lucide-react";
import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { CardRunView } from "@/application/useCases/cardOrchestration/useCardRunView";
import { lastCommand } from "@/domain/board/agentRunTimeline";
import type { CardStage } from "@/domain/board/cardStage";
import { Button } from "@/presentation/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { CardJourneyVerificationPanel } from "@/presentation/features/card-journey/CardJourneyVerificationPanel";
import { RunList } from "@/presentation/features/card-journey/run/RunList";
import { cn } from "@/presentation/lib/cn";

export type BottomTab = "output" | "raw" | "runs" | "checks";

type CardBottomPanelProps = {
  projectId: string;
  cardId: string;
  stage: CardStage;
  view: CardRunView;
  cliName: (slug: string) => string;
  tab: BottomTab;
  onTabChange: (tab: BottomTab) => void;
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

/** Text of a program, always at its end. */
function ProgramText({ text, empty, testId }: { text: string; empty: string; testId: string }) {
  const box = useRef<HTMLPreElement>(null);
  // biome-ignore lint/correctness/useExhaustiveDependencies: new text moves the end
  useEffect(() => {
    box.current?.scrollIntoView?.({ block: "end" });
  }, [text]);
  return (
    <pre
      ref={box}
      className="font-mono text-xs leading-[19px] whitespace-pre-wrap text-text-secondary"
      data-testid={testId}
    >
      {text || empty}
    </pre>
  );
}

/** What runs under the work: programs, earlier runs, and checks. */
export function CardBottomPanel({
  projectId,
  cardId,
  stage,
  view,
  cliName,
  tab,
  onTabChange,
  open,
  onOpenChange,
}: CardBottomPanelProps) {
  const { t } = useTranslation();
  const command = lastCommand(view.output?.items ?? []);
  const shown = command ? `$ ${command.kind.command}\n${command.output}` : "";
  const content = open ? "min-h-0 overflow-auto px-3.5 py-2.5" : "hidden";
  return (
    <Tabs
      value={tab}
      onValueChange={(next) => onTabChange(next as BottomTab)}
      className={cn(
        "shrink-0 gap-0 border-t border-border-hairline bg-surface-docked/80",
        open && "h-44",
      )}
      data-testid="card-bottom-panel"
    >
      <div className="flex shrink-0 items-center justify-between border-b border-border-hairline px-3.5">
        <TabsList variant="panel" aria-label={t("cardJourney.bottom.label")}>
          <TabsTrigger value="output">{t("cardJourney.bottom.output")}</TabsTrigger>
          <TabsTrigger value="raw">{t("cardJourney.bottom.raw")}</TabsTrigger>
          <TabsTrigger value="runs">{t("cardJourney.bottom.runs")}</TabsTrigger>
          {stage === "done" ? null : (
            <TabsTrigger value="checks" data-testid="card-bottom-tab-checks">
              {t("cardJourney.bottom.checks")}
            </TabsTrigger>
          )}
        </TabsList>
        <Button
          size="icon-xs"
          variant="ghost"
          aria-expanded={open}
          aria-label={t(open ? "cardJourney.bottom.close" : "cardJourney.bottom.open")}
          onClick={() => onOpenChange(!open)}
        >
          {open ? <ChevronDown aria-hidden /> : <ChevronUp aria-hidden />}
        </Button>
      </div>
      <TabsContent value="output" className={content}>
        <ProgramText
          text={shown}
          empty={t("cardJourney.bottom.noOutput")}
          testId="run-command-output"
        />
      </TabsContent>
      <TabsContent value="raw" className={content}>
        <ProgramText
          text={view.output?.raw ?? ""}
          empty={t("cardJourney.bottom.noRaw")}
          testId="live-run-transcript"
        />
      </TabsContent>
      <TabsContent value="runs" className={content}>
        <RunList
          runs={view.runs}
          running={view.running}
          shownId={view.shownId}
          cliName={cliName}
          onPick={view.pick}
        />
      </TabsContent>
      {stage === "done" ? null : (
        <TabsContent value="checks" className={content}>
          <CardJourneyVerificationPanel projectId={projectId} cardId={cardId} stage={stage} />
        </TabsContent>
      )}
    </Tabs>
  );
}
