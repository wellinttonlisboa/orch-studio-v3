import { ChevronDown } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Progress } from "@/presentation/components/ui/progress";
import { useFormats } from "@/presentation/hooks/useFormats";
import type { useMoreRows } from "@/presentation/hooks/useMoreRows";

/** The end of a list that is drawn a step at a time. */
export function UsageRowsEnd({ shown, total, next, showMore }: ReturnType<typeof useMoreRows>) {
  const { t } = useTranslation();
  const { number } = useFormats();
  if (next === 0) {
    return null;
  }
  const counted = t("usage.shown", { shown: number(shown), total: number(total) });
  return (
    <div
      className="flex items-center gap-3.5 py-3 text-xs text-text-secondary"
      data-testid="usage-rows-end"
    >
      <span className="tabular-nums">{counted}</span>
      <Progress className="h-1 w-30" value={(shown / total) * 100} aria-label={counted} />
      <Button size="sm" variant="docked" className="ml-auto text-xs" onClick={showMore}>
        <ChevronDown aria-hidden />
        {t("usage.more", { count: next })}
      </Button>
    </div>
  );
}
