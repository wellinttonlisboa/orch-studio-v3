import { Info } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { UsageGap, UsageReport } from "@/domain/usage/usageReport";
import { Notice } from "@/presentation/components/ui/notice";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

/** What is missing from the numbers: nothing unknown is a zero. */
export function UsageGaps({ report: { gaps, total } }: { report: UsageReport }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  if (gaps.length === 0) {
    return null;
  }
  const say = (gap: UsageGap) => {
    if (gap.kind === "silent_runs") {
      return t("usage.gaps.silentRuns", { count: gap.runs, name: cliName(gap.provider) });
    }
    const tokens = formats.compact(gap.tokens);
    return gap.model
      ? t("usage.gaps.unknownPrice", { model: gap.model, tokens })
      : t("usage.gaps.unknownModel", { tokens });
  };
  return (
    <Notice
      icon={Info}
      tone="you"
      title={t("usage.gaps.title", { cost: formats.usd(total.costUsd) })}
      data-testid="usage-gaps"
    >
      <ul className="mt-1 list-disc space-y-0.5 pl-4">
        {gaps.map((gap) => (
          <li key={`${gap.kind} ${gap.kind === "silent_runs" ? gap.provider : gap.model}`}>
            {say(gap)}
          </li>
        ))}
      </ul>
    </Notice>
  );
}
