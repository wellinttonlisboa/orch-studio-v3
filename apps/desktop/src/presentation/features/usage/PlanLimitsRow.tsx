import { RotateCw, SquareTerminal } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { PlanLimits } from "@/domain/usage/planLimits";
import { Button } from "@/presentation/components/ui/button";
import { CliMark } from "@/presentation/features/usage/CliMark";
import { LimitMeter } from "@/presentation/features/usage/LimitMeter";
import { signInCommand } from "@/presentation/features/usage/signInCommand";

type PlanLimitsRowProps = {
  limits: PlanLimits;
  name: string;
  asking: boolean;
  onAskAgain: () => void;
  onSignIn: () => void;
};

/** The limits of the plan of one CLI side by side, or why they are not known. */
export function PlanLimitsRow({ limits, name, asking, onAskAgain, onSignIn }: PlanLimitsRowProps) {
  const { t } = useTranslation();
  const { provider, plan, state, windows } = limits;
  const signedOut = state === "signed_out";
  return (
    <li
      className="grid gap-x-9 gap-y-3 border-b border-border-hairline py-5 md:grid-cols-[12rem_minmax(0,1fr)]"
      data-testid={`plan-limits-${provider}`}
    >
      <div>
        <h3 className="flex items-center gap-2 text-sm font-semibold">
          <CliMark slug={provider} />
          {name}
        </h3>
        {plan ? (
          <p className="pl-[18px] text-xs text-text-muted">
            {t("usage.limits.plan", { plan: plan.charAt(0).toUpperCase() + plan.slice(1) })}
          </p>
        ) : null}
      </div>
      {state === "known" ? (
        <div className="grid gap-x-8 gap-y-4 sm:grid-cols-3">
          {windows.map((own) => (
            <LimitMeter key={`${own.kind} ${own.model} ${own.lengthMinutes}`} window={own} />
          ))}
        </div>
      ) : (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
          <p className="text-[13px] text-text-secondary">
            {t(`usage.limits.state.${state}`, { name, command: signInCommand(provider) })}
          </p>
          {signedOut ? (
            <Button size="sm" variant="outline" onClick={onSignIn}>
              <SquareTerminal aria-hidden />
              {t("usage.limits.openTerminal")}
            </Button>
          ) : null}
          {signedOut || state === "failed" ? (
            <Button size="sm" variant="ghost" disabled={asking} onClick={onAskAgain}>
              <RotateCw aria-hidden />
              {t("usage.limits.again")}
            </Button>
          ) : null}
        </div>
      )}
    </li>
  );
}
