import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { CardRunView } from "@/application/useCases/cardOrchestration/useCardRunView";
import { lastCommand } from "@/domain/agentRun/agentRunTimeline";
import type { CardStage } from "@/domain/board/cardStage";
import { PageTabs } from "@/presentation/features/bottom-panel/PageTabs";
import { CardJourneyVerificationPanel } from "@/presentation/features/card-journey/CardJourneyVerificationPanel";
import { RunList } from "@/presentation/features/card-journey/RunList";

type CardBottomTabsProps = {
  projectId: string;
  cardId: string;
  stage: CardStage;
  view: CardRunView;
  cliName: (slug: string) => string;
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

/** What the card puts beside the terminals: programs, earlier runs, and checks. */
export function CardBottomTabs({ projectId, cardId, stage, view, cliName }: CardBottomTabsProps) {
  const { t } = useTranslation();
  const command = lastCommand(view.output?.items ?? []);
  const checks = stage === "done" ? [] : [{ id: "checks", label: t("cardJourney.bottom.checks") }];
  const content = (id: string) => {
    switch (id) {
      case "output":
        return (
          <ProgramText
            text={command ? `$ ${command.kind.command}\n${command.output}` : ""}
            empty={t("cardJourney.bottom.noOutput")}
            testId="run-command-output"
          />
        );
      case "raw":
        return (
          <ProgramText
            text={view.output?.raw ?? ""}
            empty={t("cardJourney.bottom.noRaw")}
            testId="live-run-transcript"
          />
        );
      case "checks":
        return stage === "done" ? null : (
          <CardJourneyVerificationPanel projectId={projectId} cardId={cardId} stage={stage} />
        );
      default:
        return (
          <RunList
            runs={view.runs}
            running={view.running}
            shownId={view.shownId}
            cliName={cliName}
            onPick={view.pick}
          />
        );
    }
  };
  return (
    <PageTabs
      tabs={[
        { id: "output", label: t("cardJourney.bottom.output"), working: view.running },
        { id: "raw", label: t("cardJourney.bottom.raw") },
        {
          id: "runs",
          label: t("cardJourney.bottom.runs"),
          count: view.runs.length > 0 ? String(view.runs.length) : undefined,
        },
        ...checks,
      ]}
      first={view.running ? "output" : "runs"}
    >
      {content}
    </PageTabs>
  );
}
