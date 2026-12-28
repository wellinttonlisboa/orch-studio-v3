import { useTranslation } from "react-i18next";
import type { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import type { PlanLimits } from "@/domain/usage/planLimits";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Spinner } from "@/presentation/components/ui/spinner";
import { PlanLimitsRow } from "@/presentation/features/usage/PlanLimitsRow";
import { useSignInTerminal } from "@/presentation/features/usage/useSignInTerminal";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

type PlanLimitsSectionProps = ReturnType<typeof usePlanLimits> & {
  /** Whether the person wants to see the ones of a CLI. */
  isPicked: (limits: PlanLimits) => boolean;
};

/** The limits of the plans. They are of the whole computer, whatever the project. */
export function PlanLimitsSection({ limits, askAgain, asking, isPicked }: PlanLimitsSectionProps) {
  const { t, i18n } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const signIn = useSignInTerminal();
  const checkedAt = limits.data?.[0]?.checkedAtUnixMs;
  const seen = limits.data?.filter(isPicked) ?? [];
  const told = seen.filter((own) => own.state !== "not_told");
  const untold = seen.filter((own) => own.state === "not_told");
  const names = new Intl.ListFormat(i18n.language).format(
    untold.map((own) => cliName(own.provider)),
  );
  return (
    <section data-testid="plan-limits">
      <p className="flex items-center gap-2 text-[13px] text-text-secondary">
        <span className="h-3.5 w-0.5 shrink-0 rounded-full bg-text-primary" aria-hidden />
        <span>
          {t("usage.limits.hint")}{" "}
          {checkedAt ? t("usage.limits.checked", { ago: formats.ago(checkedAt) }) : null}
        </span>
      </p>
      {limits.error ? <RequestErrorText error={limits.error} /> : null}
      {limits.isPending ? (
        <p className="flex items-center gap-2 py-5 text-[13px] text-text-secondary" role="status">
          <Spinner />
          {t("usage.limits.asking")}
        </p>
      ) : null}
      {limits.data?.length === 0 ? (
        <p className="py-5 text-[13px] text-text-secondary">{t("usage.limits.none")}</p>
      ) : null}
      <ul>
        {told.map((own) => (
          <PlanLimitsRow
            key={own.provider}
            limits={own}
            name={cliName(own.provider)}
            asking={asking}
            onAskAgain={() => askAgain()}
            onSignIn={() => signIn(own.provider)}
          />
        ))}
      </ul>
      {untold.length > 0 ? (
        <p className="pt-4 text-[13px] text-text-muted">
          {t("usage.limits.untold", { count: untold.length, names })}
        </p>
      ) : null}
    </section>
  );
}
