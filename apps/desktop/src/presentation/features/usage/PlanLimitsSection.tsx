import { RotateCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { Spinner } from "@/presentation/components/ui/spinner";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { PlanLimitsCard } from "@/presentation/features/usage/PlanLimitsCard";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

/** The limits of the plans. They are of the whole computer, whatever the project. */
export function PlanLimitsSection() {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const { limits, askAgain, asking } = usePlanLimits(true);
  const { places, open } = useBottomTerminals();
  const checkedAt = limits.data?.[0]?.checkedAtUnixMs;
  const ask = () => askAgain();
  return (
    <section className="space-y-3" data-testid="plan-limits">
      <header className="flex flex-wrap items-center gap-x-2.5">
        <h2 className="text-[15px] font-semibold">{t("usage.limits.title")}</h2>
        <p className="text-[13px] text-text-muted">
          {t("usage.limits.hint")}{" "}
          {checkedAt ? t("usage.limits.checked", { ago: formats.ago(checkedAt) }) : null}
        </p>
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={t("usage.limits.refresh")}
          disabled={asking || limits.isFetching}
          onClick={ask}
        >
          <RotateCw className={cn(asking && "animate-spin")} aria-hidden />
        </Button>
      </header>
      {limits.error ? <RequestErrorText error={limits.error} /> : null}
      {limits.isPending ? (
        <p className="flex items-center gap-2 text-[13px] text-text-secondary" role="status">
          <Spinner />
          {t("usage.limits.asking")}
        </p>
      ) : null}
      {limits.data?.length === 0 ? (
        <p className="text-[13px] text-text-secondary">{t("usage.limits.none")}</p>
      ) : null}
      <div className="grid grid-cols-[repeat(auto-fit,minmax(17rem,1fr))] gap-3">
        {limits.data?.map((own) => (
          <PlanLimitsCard
            key={own.provider}
            limits={own}
            name={cliName(own.provider)}
            asking={asking}
            onAskAgain={ask}
            onOpenTerminal={(command) => open(places[0] ?? { type: "home" }, command)}
          />
        ))}
      </div>
    </section>
  );
}
