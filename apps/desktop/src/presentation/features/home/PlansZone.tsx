import { useTranslation } from "react-i18next";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { CliLogo } from "@/presentation/components/CliLogo";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { LimitMeter } from "@/presentation/features/usage/LimitMeter";
import { useCliName } from "@/presentation/hooks/useCliName";

/** How much is left of each plan, with all of its limits side by side. Only the ones that tell. */
export function PlansZone() {
  const { t } = useTranslation();
  const cliName = useCliName();
  const plans = (usePlanLimits(true).limits.data ?? []).filter(
    (own) => own.state === "known" && own.windows.length > 0,
  );
  if (plans.length === 0) {
    return null;
  }
  return (
    <HomeZone title={t("home.plans.title")} data-testid="home-plans">
      <HomeFrame>
        <ul>
          {plans.map(({ provider, plan, windows }) => (
            <li
              key={provider}
              className="grid items-center gap-x-8 gap-y-3 border-t border-border-hairline px-4 py-3.5 first:border-t-0 md:grid-cols-[11rem_minmax(0,1fr)]"
            >
              <div className="flex min-w-0 items-center gap-3">
                <CliLogo slug={provider} />
                <div className="min-w-0">
                  <h3 className="truncate text-[13px] font-semibold">{cliName(provider)}</h3>
                  {plan ? (
                    <p className="truncate text-xs text-text-muted">
                      {t("usage.limits.plan", {
                        plan: plan.charAt(0).toUpperCase() + plan.slice(1),
                      })}
                    </p>
                  ) : null}
                </div>
              </div>
              <div className="grid items-start gap-x-8 gap-y-4 sm:grid-cols-[repeat(auto-fit,minmax(13rem,1fr))]">
                {windows.map((own) => (
                  <LimitMeter key={`${own.kind} ${own.model} ${own.lengthMinutes}`} window={own} />
                ))}
              </div>
            </li>
          ))}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
