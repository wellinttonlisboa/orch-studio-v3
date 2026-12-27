import { useTranslation } from "react-i18next";
import type { ModelUsage } from "@/domain/usage/usageReport";
import { NUMBERS, Table, TableCell, TableHead } from "@/presentation/components/ui/table";
import { CliMark } from "@/presentation/features/usage/CliMark";
import { UsageCard } from "@/presentation/features/usage/UsageCard";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

/** What each model consumed. */
export function ModelUsageTable({ models }: { models: ModelUsage[] }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { compact, usd } = useFormats();
  return (
    <UsageCard title={t("usage.models.title")} data-testid="usage-by-model">
      <Table>
        <thead>
          <tr>
            <TableHead>{t("usage.column.model")}</TableHead>
            <TableHead className={NUMBERS}>{t("usage.column.input")}</TableHead>
            <TableHead className={NUMBERS}>{t("usage.column.output")}</TableHead>
            <TableHead className={NUMBERS}>{t("usage.column.cost")}</TableHead>
          </tr>
        </thead>
        <tbody>
          {models.map(({ provider, model, amount }) => (
            <tr key={`${provider} ${model}`}>
              <TableCell className="break-all">
                <span className="flex items-center gap-2" title={cliName(provider)}>
                  <CliMark slug={provider} />
                  {model ?? t("usage.models.unknown", { name: cliName(provider) })}
                </span>
              </TableCell>
              <TableCell className={NUMBERS}>
                {compact(amount.inputTokens + amount.cachedTokens)}
              </TableCell>
              <TableCell className={NUMBERS}>{compact(amount.outputTokens)}</TableCell>
              <TableCell className={NUMBERS}>{usd(amount.costUsd)}</TableCell>
            </tr>
          ))}
        </tbody>
      </Table>
    </UsageCard>
  );
}
