import { GitBranch, Monitor } from "lucide-react";
import { type ReactNode, useId } from "react";
import { useTranslation } from "react-i18next";

type SettingGroupProps = {
  title: string;
  /** Who else gets what is chosen here. */
  place: "team" | "computer";
  actions?: ReactNode;
  children: ReactNode;
  "data-testid"?: string;
};

/** Settings that belong together, and where they are kept. */
export function SettingGroup({
  title,
  place,
  actions,
  children,
  "data-testid": testId,
}: SettingGroupProps) {
  const { t } = useTranslation();
  const id = useId();
  const Icon = place === "team" ? GitBranch : Monitor;
  return (
    <section className="space-y-2" aria-labelledby={id} data-testid={testId}>
      <header className="flex min-h-8 flex-wrap items-center gap-x-2.5 gap-y-1 px-0.5">
        <h3 id={id} className="text-sm font-semibold">
          {title}
        </h3>
        <span className="flex items-center gap-1.5 text-[13px] text-text-secondary">
          <Icon className="size-3" aria-hidden />
          {t(`settings.place.${place}`)}
        </span>
        {actions ? <div className="ml-auto">{actions}</div> : null}
      </header>
      <div className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
        {children}
      </div>
    </section>
  );
}
