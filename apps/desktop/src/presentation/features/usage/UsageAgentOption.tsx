import { useId } from "react";
import { useTranslation } from "react-i18next";
import { type ProviderUsage, tokensOf } from "@/domain/usage/usageReport";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { cliColor } from "@/presentation/features/usage/cliColor";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

type UsageAgentOptionProps = {
  slug: string;
  /** None when it only has limits or an account. */
  usage: ProviderUsage | undefined;
  /** Cost of all of them. */
  whole: number;
  checked: boolean;
  onCheck: (on: boolean) => void;
  /** Leaves the others out. */
  onOnly: () => void;
};

/** An agent to count or to leave out, with what it consumed. */
export function UsageAgentOption(props: UsageAgentOptionProps) {
  const { slug, usage, whole, checked, onCheck, onOnly } = props;
  const { t } = useTranslation();
  const name = useCliName()(slug);
  const formats = useFormats();
  const id = useId();
  return (
    <li className="group flex h-13 items-center gap-3 rounded-lg pr-2.5 pl-2.5 has-focus-visible:bg-surface-interactive hover:bg-surface-interactive">
      <Checkbox
        id={id}
        checked={checked}
        onCheckedChange={(on) => onCheck(on === true)}
        data-testid={`usage-filter-${slug}`}
      />
      <label htmlFor={id} className="flex h-full min-w-0 flex-1 items-center gap-3">
        <CliLogo slug={slug} />
        <span className="min-w-0">
          <span className="block truncate text-[13px] font-semibold">{name}</span>
          <span className="block truncate text-xs text-text-muted">
            {usage
              ? t("usage.filter.used", {
                  tokens: formats.compact(tokensOf(usage.amount)),
                  ago: formats.ago(usage.lastUsedAtUnixMs),
                })
              : t("usage.filter.idle")}
          </span>
        </span>
      </label>
      <Button
        size="xs"
        variant="outline"
        className="opacity-0 group-has-focus-visible:opacity-100 group-hover:opacity-100"
        aria-label={t("usage.filter.onlyOf", { name })}
        onClick={onOnly}
        data-testid={`usage-filter-only-${slug}`}
      >
        {t("usage.filter.only")}
      </Button>
      {usage ? (
        <span className="w-20 shrink-0 space-y-1.5 text-right text-[13px] font-semibold tabular-nums">
          {formats.usd(usage.amount.costUsd)}
          <span className="block h-[3px] rounded-full bg-border-hairline" aria-hidden>
            <span
              className="block h-full rounded-full"
              style={{
                width: `${whole > 0 ? (usage.amount.costUsd / whole) * 100 : 0}%`,
                background: cliColor(slug),
              }}
            />
          </span>
        </span>
      ) : null}
    </li>
  );
}
