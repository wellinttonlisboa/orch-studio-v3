import { ChevronDown } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Progress } from "@/presentation/components/ui/progress";
import { Spinner } from "@/presentation/components/ui/spinner";
import { useFormats } from "@/presentation/hooks/useFormats";
import type { MoreRows } from "@/presentation/hooks/useMoreRows";
import { cn } from "@/presentation/lib/cn";

type RowsEndProps = MoreRows & {
  /** The rows that were asked for are on their way. */
  busy?: boolean;
  className?: string;
};

/** The end of a list that is drawn a step at a time. */
export function RowsEnd({ shown, total, next, showMore, busy, className }: RowsEndProps) {
  const { t } = useTranslation();
  const { number } = useFormats();
  if (next === 0) {
    return null;
  }
  const counted = t("list.shown", { shown: number(shown), total: number(total) });
  return (
    <div
      className={cn("flex items-center gap-3.5 py-3 text-xs text-text-secondary", className)}
      data-testid="rows-end"
    >
      <span className="tabular-nums">{counted}</span>
      <Progress className="h-1 w-30" value={(shown / total) * 100} aria-label={counted} />
      <Button
        size="sm"
        variant="docked"
        className="ml-auto text-xs"
        disabled={busy}
        onClick={showMore}
      >
        {busy ? <Spinner /> : <ChevronDown aria-hidden />}
        {t("list.more", { count: next })}
      </Button>
    </div>
  );
}
