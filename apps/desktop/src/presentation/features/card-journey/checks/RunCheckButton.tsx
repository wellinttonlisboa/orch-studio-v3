import { useTranslation } from "react-i18next";
import type { SpecCheck } from "@/domain/board/cardChecks";
import { Button } from "@/presentation/components/ui/button";
import { Spinner } from "@/presentation/components/ui/spinner";

/** How the checks of a card run. */
export type CheckRuns = {
  /** Whether an agent works on the card. */
  busy: boolean;
  /** The check that works now. */
  current: SpecCheck | null;
  run: (check: SpecCheck) => void;
};

type RunCheckButtonProps = { check: SpecCheck; runs: CheckRuns; again: boolean };

/** Asks an agent to look. */
export function RunCheckButton({ check, runs, again }: RunCheckButtonProps) {
  const { t } = useTranslation();
  const working = runs.current === check;
  return (
    <Button
      size="sm"
      variant="outline"
      className="shrink-0"
      disabled={runs.busy}
      data-testid={`card-check-run-${check}`}
      onClick={() => runs.run(check)}
    >
      {working ? <Spinner /> : null}
      {t(working ? "cardChecks.working" : again ? "cardChecks.again" : "cardChecks.run")}
    </Button>
  );
}
