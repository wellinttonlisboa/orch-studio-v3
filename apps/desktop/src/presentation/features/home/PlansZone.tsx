import { useTranslation } from "react-i18next";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { needsAttention, weekOf } from "@/domain/usage/planLimits";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Meter } from "@/presentation/components/ui/meter";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

/** How much is left of each plan. Only the ones that tell it. */
export function PlansZone() {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const plans = (usePlanLimits(true).limits.data ?? []).flatMap((plan) => {
    const window = plan.state === "known" ? (weekOf(plan) ?? plan.windows[0]) : undefined;
    return window ? [{ provider: plan.provider, window }] : [];
  });
  if (plans.length === 0) {
    return null;
  }
  return (
    <HomeZone title={t("home.plans.title")} data-testid="home-plans">
      <HomeFrame className="space-y-3.5 p-4">
        {plans.map(({ provider, window }) => {
          const isNear = needsAttention(window, Date.now());
          const name = t(`usage.window.${window.kind}`, {
            model: window.model,
            hours: Math.round((window.lengthMinutes ?? 0) / 60),
          });
          const back = window.resetsAtUnixMs
            ? t("home.plans.back", { when: formats.soon(window.resetsAtUnixMs) })
            : null;
          return (
            <div key={provider} className="flex items-center gap-3">
              <CliLogo slug={provider} />
              <div className="min-w-0 flex-1 space-y-1.5">
                <p className="flex justify-between gap-2 text-[13px] font-semibold">
                  {cliName(provider)}
                  <span className="tabular-nums">{formats.percent(window.usedPercent / 100)}</span>
                </p>
                <Meter
                  className="h-1.5"
                  label={`${cliName(provider)}: ${name}`}
                  percent={window.usedPercent}
                  tone={isNear ? "attention" : "normal"}
                />
                <p className={cn("text-xs", isNear ? "text-status-amber" : "text-text-muted")}>
                  {[name, back].filter(Boolean).join(" · ")}
                </p>
              </div>
            </div>
          );
        })}
      </HomeFrame>
    </HomeZone>
  );
}
