import { Check } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useApproveCardGate } from "@/application/useCases/cardOrchestration/useApproveCardGate";
import { JOURNEY_HUMAN_GATES } from "@/domain/board/humanGate";
import { Button } from "@/presentation/components/ui/button";
import { Pane } from "@/presentation/components/ui/pane";

type CardGatesPaneProps = {
  projectId: string;
  cardId: string;
  approved: readonly string[];
  pending: string | null;
};

/** Documents that wait for the approval of a person. */
export function CardGatesPane({ projectId, cardId, approved, pending }: CardGatesPaneProps) {
  const { t } = useTranslation();
  const approve = useApproveCardGate(projectId, cardId);
  const done = JOURNEY_HUMAN_GATES.filter((gate) => approved.includes(gate)).length;
  return (
    <Pane
      title={t("cardJourney.pane.gates")}
      aside={t("cardJourney.pane.doneOf", { done, total: JOURNEY_HUMAN_GATES.length })}
      data-testid="card-journey-gates"
    >
      <ul className="space-y-1">
        {JOURNEY_HUMAN_GATES.map((gate, index) => (
          <li key={gate} className="flex h-7 items-center gap-2 text-[13px]">
            <span className="flex-1 truncate">{t(`cardJourney.gate.${gate}`)}</span>
            {approved.includes(gate) ? (
              <span
                className="flex items-center gap-1 text-xs text-status-emerald"
                data-testid={`card-gate-${index + 1}`}
              >
                <Check className="size-3.5" aria-hidden />
                {t("cardJourney.gate.approved")}
              </span>
            ) : (
              <Button
                size="xs"
                variant={pending === gate ? "default" : "outline"}
                disabled={approve.isPending}
                data-testid={`card-gate-${index + 1}`}
                aria-label={t("cardJourney.gate.approveNamed", {
                  gate: t(`cardJourney.gate.${gate}`),
                })}
                onClick={() => approve.mutate(gate)}
              >
                {t("cardJourney.gate.approve")}
              </Button>
            )}
          </li>
        ))}
      </ul>
    </Pane>
  );
}
