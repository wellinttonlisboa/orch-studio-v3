import { useTranslation } from "react-i18next";

const STEPS = ["draft", "approve", "waves", "review"] as const;

/** Four steps of an initiative, shown while the composer is empty. */
export function InitiativeHowItWorks() {
  const { t } = useTranslation();
  return (
    <div className="mt-5 rounded-xl border border-border-hairline bg-surface-elevated px-4 py-3 text-left">
      <div className="mb-3 flex items-center justify-between gap-3">
        <p className="text-[13px] font-semibold">{t("missionControl.request.initiative.how")}</p>
        <p className="text-[11px] text-text-muted">
          {t("missionControl.request.initiative.cancelHint")}
        </p>
      </div>
      <ol className="grid grid-cols-4 gap-3">
        {STEPS.map((step, index) => (
          <li key={step} className="min-w-0">
            <p className="flex items-center gap-1.5 text-[12px] font-semibold">
              <span className="grid size-5 shrink-0 place-items-center rounded-full bg-accent-muted text-[11px] text-accent-brand-bright">
                {index + 1}
              </span>
              {t(`missionControl.request.initiative.step.${step}`)}
            </p>
            <p className="mt-1 text-[11px] leading-4 text-text-muted">
              {t(`missionControl.request.initiative.stepHint.${step}`)}
            </p>
          </li>
        ))}
      </ol>
    </div>
  );
}
