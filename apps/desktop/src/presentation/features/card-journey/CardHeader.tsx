import { Link } from "@tanstack/react-router";
import { ChevronLeft, GitBranch, Play, RotateCcw, Square } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCardWorktreeSpec } from "@/application/useCases/worktree/useCardWorktreeSpec";
import type { AgentRunOutput } from "@/domain/agentRun/agentRun";
import type { BoardCard } from "@/domain/board/card";
import type { CardWorkStage } from "@/domain/board/cardStage";
import { RunStatus } from "@/presentation/components/agent-run/RunStatus";
import { Alert, AlertDescription } from "@/presentation/components/ui/alert";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { StatusPill } from "@/presentation/components/ui/status-pill";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/presentation/components/ui/tooltip";
import { catalogBoardColumn } from "@/presentation/features/board/catalogBoardColumn";
import { StageStepper } from "@/presentation/features/card-journey/StageStepper";

type CardHeaderProps = {
  projectId: string;
  card: BoardCard;
  output: AgentRunOutput | null;
  running: boolean;
  /** Whether the stage already had a run. */
  ranBefore: boolean;
  busy: boolean;
  onRun: () => void;
  onStop: () => void;
  /** Leads to what the agent asks, when that is not on screen. */
  onAnswer?: () => void;
  onStageClick: (stage: CardWorkStage) => void;
  /** The document that waits for this person. */
  approval?: { label: string; pending: boolean; onApprove: () => void };
  transition: {
    pending: boolean;
    canReopen: boolean;
    canAdvance: boolean;
    /** Why the card cannot advance. */
    hint: string | null;
    error: string | null;
    onReopen: () => void;
    onAdvance: () => void;
  };
};

/** The card, its agent, and its way to the release. */
export function CardHeader({
  projectId,
  card,
  output,
  running,
  ranBefore,
  busy,
  onRun,
  onStop,
  onAnswer,
  onStageClick,
  approval,
  transition,
}: CardHeaderProps) {
  const { t } = useTranslation();
  const branch = useCardWorktreeSpec(projectId, card.id).data?.branchName;
  const { hint } = transition;
  return (
    <header className="shrink-0 space-y-2 border-b border-border-hairline px-4 py-2.5">
      <div className="flex min-h-8 items-center gap-2">
        <Button size="icon-xs" variant="ghost" asChild>
          <Link to="/board" aria-label={t("cardJourney.backToBoard")}>
            <ChevronLeft aria-hidden />
          </Link>
        </Button>
        <h1 className="min-w-0 truncate text-lg font-bold tracking-tight" title={card.id}>
          {card.title}
        </h1>
        <Badge variant="secondary" className="shrink-0">
          {t(`board.card.size.${card.cardSize}`)}
        </Badge>
        {card.boardColumn ? (
          <StatusPill
            column={catalogBoardColumn(card.boardColumn)}
            density="compact"
            className="shrink-0"
          >
            {t(`board.column.${card.boardColumn}`)}
          </StatusPill>
        ) : null}
        {branch ? (
          <span className="hidden min-w-0 items-center gap-1 font-mono text-xs text-text-secondary lg:flex">
            <GitBranch className="size-3 shrink-0 text-text-muted" aria-hidden />
            <span className="truncate">{branch}</span>
          </span>
        ) : null}
        <span className="flex-1" />
        {output ? <RunStatus output={output} /> : null}
        {onAnswer ? (
          <Button size="sm" onClick={onAnswer}>
            {t("cardJourney.request.answerNow")}
          </Button>
        ) : null}
        {running ? (
          <Button
            size="sm"
            variant="outline"
            className="border-status-rose/40 text-status-rose hover:bg-status-rose/10 hover:text-status-rose dark:border-status-rose/40"
            data-testid="live-run-stop"
            disabled={busy}
            onClick={onStop}
          >
            <Square aria-hidden />
            {t("cardJourney.run.stop")}
          </Button>
        ) : card.stage === "done" ? null : (
          <Button
            size="sm"
            variant={ranBefore || approval ? "outline" : "default"}
            data-testid="live-run-start"
            disabled={busy}
            onClick={onRun}
          >
            {ranBefore ? <RotateCcw aria-hidden /> : <Play aria-hidden />}
            {t(ranBefore ? "cardJourney.run.again" : "cardJourney.run.start")}
          </Button>
        )}
        {approval ? (
          <Button
            size="sm"
            data-testid="card-journey-approve"
            disabled={approval.pending}
            onClick={approval.onApprove}
          >
            {approval.label}
          </Button>
        ) : null}
      </div>
      <div className="flex items-center gap-3">
        <StageStepper
          stages={card.stages}
          currentStage={card.stage}
          running={running}
          onStageClick={onStageClick}
        />
        <div className="flex shrink-0 items-center gap-2" data-testid="card-journey-transition">
          <Button
            size="xs"
            variant="ghost"
            data-testid="card-journey-reopen"
            disabled={!transition.canReopen || transition.pending}
            onClick={transition.onReopen}
          >
            {t("cardJourney.transition.reopen")}
          </Button>
          <TooltipProvider delayDuration={200}>
            <Tooltip>
              <TooltipTrigger asChild>
                <span className="inline-flex">
                  <Button
                    size="xs"
                    variant="outline"
                    data-testid="card-journey-advance"
                    aria-describedby={hint ? "card-journey-advance-hint" : undefined}
                    disabled={!transition.canAdvance || transition.pending}
                    onClick={transition.onAdvance}
                  >
                    {t("cardJourney.transition.advance")}
                  </Button>
                </span>
              </TooltipTrigger>
              {hint ? (
                <TooltipContent data-testid="card-journey-advance-block-hint">
                  {hint}
                </TooltipContent>
              ) : null}
            </Tooltip>
          </TooltipProvider>
        </div>
      </div>
      {hint ? (
        <p
          id="card-journey-advance-hint"
          className="text-xs text-text-muted"
          data-testid="card-journey-advance-block-inline"
        >
          {hint}
        </p>
      ) : null}
      {transition.error ? (
        <Alert variant="destructive" data-testid="card-journey-transition-error">
          <AlertDescription>{transition.error}</AlertDescription>
        </Alert>
      ) : null}
    </header>
  );
}
