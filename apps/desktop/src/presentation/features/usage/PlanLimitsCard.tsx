import { RotateCw, SquareTerminal } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { PlanLimits } from "@/domain/usage/planLimits";
import { Button } from "@/presentation/components/ui/button";
import { LimitMeter } from "@/presentation/features/usage/LimitMeter";
import { UsageCard } from "@/presentation/features/usage/UsageCard";

/** What signs in to each CLI that tells its limits. */
const SIGN_IN: Record<string, string> = {
  claude_code: "claude auth login",
  codex_cli: "codex login",
};

type PlanLimitsCardProps = {
  limits: PlanLimits;
  name: string;
  asking: boolean;
  onAskAgain: () => void;
  onOpenTerminal: (command: string) => void;
};

/** The limits of the plan of one CLI, or why they are not known. */
export function PlanLimitsCard(props: PlanLimitsCardProps) {
  const { limits, name, asking, onAskAgain, onOpenTerminal } = props;
  const { t } = useTranslation();
  const command = SIGN_IN[limits.provider] ?? "";
  const signedOut = limits.state === "signed_out";
  const plan = limits.plan ? limits.plan.charAt(0).toUpperCase() + limits.plan.slice(1) : null;
  return (
    <UsageCard
      title={
        <>
          {name}
          {plan ? (
            <span className="ml-2 text-xs font-normal text-text-muted">
              {t("usage.limits.plan", { plan })}
            </span>
          ) : null}
        </>
      }
      data-testid={`plan-limits-${limits.provider}`}
    >
      {limits.state === "known" && limits.windows.length > 0 ? (
        limits.windows.map((own) => (
          <LimitMeter key={`${own.kind} ${own.model} ${own.lengthMinutes}`} window={own} />
        ))
      ) : (
        <p className="text-[13px] text-text-secondary">
          {t(`usage.limits.state.${limits.state === "known" ? "not_told" : limits.state}`, {
            name,
            command,
          })}
        </p>
      )}
      {signedOut || limits.state === "failed" ? (
        <div className="flex flex-wrap gap-2">
          {signedOut ? (
            <Button size="sm" variant="outline" onClick={() => onOpenTerminal(command)}>
              <SquareTerminal aria-hidden />
              {t("usage.limits.openTerminal")}
            </Button>
          ) : null}
          <Button size="sm" variant="ghost" disabled={asking} onClick={onAskAgain}>
            <RotateCw aria-hidden />
            {t("usage.limits.again")}
          </Button>
        </div>
      ) : null}
    </UsageCard>
  );
}
