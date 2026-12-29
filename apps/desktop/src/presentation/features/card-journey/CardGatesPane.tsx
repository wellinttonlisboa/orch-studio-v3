import { Check } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useApproveCardGate } from "@/application/useCases/cardOrchestration/useApproveCardGate";
import type { CardSize } from "@/domain/board/cardSize";
import { gateNameKey, journeyGates } from "@/domain/board/humanGate";
import { Button } from "@/presentation/components/ui/button";
import { Pane } from "@/presentation/components/ui/pane";

type CardGatesPaneProps = {
  projectId: string;
  cardId: string;
  size: CardSize;
  approved: readonly string[];
  pending: string | null;
};

/** Documents that wait for the approval of a person. */
export function CardGatesPane({ projectId, cardId, size, approved, pending }: CardGatesPaneProps) {
  const { t } = useTranslation();
  const approve = useApproveCardGate(projectId, cardId);
  const gates = journeyGates(size);
  const done = gates.filter((gate) => approved.includes(gate)).length;
  return (
    <Pane
      title={t("cardJourney.pane.gates")}
      aside={t("cardJourney.pane.doneOf", { done, total: gates.length })}
      data-testid="card-journey-gates"
    >
      <ul className="space-y-1">
        {gates.map((gate, index) => (
          <li key={gate} className="flex h-7 items-center gap-2 text-[13px]">
            <span className="flex-1 truncate">{t(gateNameKey(gate, size))}</span>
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
                  gate: t(gateNameKey(gate, size)),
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
