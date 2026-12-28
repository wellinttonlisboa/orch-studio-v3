import { ChevronDown } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { ProviderUsage } from "@/domain/usage/usageReport";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { byCli } from "@/presentation/features/usage/cliColor";
import { UsageAgentOption } from "@/presentation/features/usage/UsageAgentOption";
import { useCliName } from "@/presentation/hooks/useCliName";

type UsageAgentFilterProps = {
  /** The ones with something to show. */
  known: string[];
  /** What each one consumed in the period, also the ones that are left out. */
  usage: ProviderUsage[];
  /** Empty for all of them. */
  picked: string[];
  onPick: (picked: string[]) => void;
};

/** Which agents the whole screen is about. */
export function UsageAgentFilter({ known, usage, picked, onPick }: UsageAgentFilterProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const installed = useDetectedAgents().data?.agents.filter((own) => own.installed) ?? [];
  const options = [...new Set([...known, ...picked])].sort(byCli);
  const idle = installed.map((own) => own.kind).filter((slug) => !options.includes(slug));
  const counted = picked.length === 0 ? options : picked;
  const isAll = counted.length === options.length;
  const [only] = counted;
  if (!only) {
    return null;
  }
  const name =
    counted.length === 1
      ? cliName(only)
      : isAll
        ? t("usage.filter.all")
        : t("usage.filter.some", { count: counted.length, total: options.length });
  const logos = counted.map((slug) => (
    <CliLogo key={slug} slug={slug} className="size-5 rounded-[5px]" />
  ));
  if (options.length === 1) {
    return (
      <span
        className="inline-flex h-8 items-center gap-2 rounded-md border border-border-hairline bg-surface-docked pr-3 pl-1.5 text-xs font-medium"
        data-testid="usage-filter"
      >
        {logos}
        {name}
      </span>
    );
  }
  // Everything picked, or nothing, is the same as no filter.
  const pick = (own: string[]) => onPick(own.length === options.length ? [] : own.sort(byCli));
  const amountOf = (slug: string) => usage.find((own) => own.id === slug);
  const whole = usage.reduce((sum, own) => sum + own.amount.costUsd, 0);
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          size="sm"
          variant="docked"
          className="gap-2 pl-1.5! text-xs"
          aria-label={t("usage.filter.label", { name })}
          data-testid="usage-filter"
        >
          <span className="flex gap-[3px]">{logos}</span>
          {name}
          <ChevronDown className="text-text-muted" aria-hidden />
        </Button>
      </PopoverTrigger>
      <PopoverContent
        align="start"
        sideOffset={8}
        className="w-124 max-w-[calc(100vw-2rem)] rounded-xl p-1.5"
        data-testid="usage-filter-menu"
      >
        <header className="flex h-9 items-center border-b border-border-hairline px-2.5 pb-1.5 text-[13px] font-semibold">
          {t("usage.filter.title")}
          {isAll ? null : (
            <Button
              variant="link"
              className="ml-auto h-auto p-0 text-xs text-accent-brand-bright"
              onClick={() => pick([])}
            >
              {t("usage.filter.markAll")}
            </Button>
          )}
        </header>
        <ul className="max-h-[60vh] overflow-y-auto py-1">
          {options.map((slug) => (
            <UsageAgentOption
              key={slug}
              slug={slug}
              usage={amountOf(slug)}
              whole={whole}
              checked={counted.includes(slug)}
              onCheck={(on) =>
                pick(on ? [...counted, slug] : counted.filter((own) => own !== slug))
              }
              onOnly={() => pick([slug])}
            />
          ))}
          {idle.length > 0 ? (
            <li className="px-2.5 pt-2.5 pb-1 text-xs font-semibold text-text-muted">
              {t("usage.filter.idle")}
            </li>
          ) : null}
          {idle.sort(byCli).map((slug) => (
            <li
              key={slug}
              className="flex h-10 items-center gap-3 pr-2.5 pl-9.5 text-[13px] text-text-muted"
              data-testid={`usage-filter-idle-${slug}`}
            >
              <CliLogo slug={slug} className="size-7 opacity-50" />
              {cliName(slug)}
            </li>
          ))}
        </ul>
        <p className="border-t border-border-hairline px-2.5 pt-2.5 pb-1.5 text-xs text-text-muted">
          {t("usage.filter.where")}
        </p>
      </PopoverContent>
    </Popover>
  );
}
