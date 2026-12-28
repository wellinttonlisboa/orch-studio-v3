import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { useFormats } from "@/presentation/hooks/useFormats";
import type { useMoreOnScroll } from "@/presentation/hooks/useMoreOnScroll";

type UsageRowsEndProps = ReturnType<typeof useMoreOnScroll> & { total: number };

/** The end of a list that is drawn little by little. The button is for who does not scroll. */
export function UsageRowsEnd({ shown, total, hasMore, endRef, showMore }: UsageRowsEndProps) {
  const { t } = useTranslation();
  const { number } = useFormats();
  if (!hasMore) {
    return null;
  }
  return (
    <div
      ref={endRef}
      className="flex items-center gap-3 py-2 text-xs text-text-muted"
      data-testid="usage-rows-end"
    >
      <span>{t("usage.shown", { shown: number(shown), total: number(total) })}</span>
      <Button size="xs" variant="ghost" onClick={showMore}>
        {t("usage.more")}
      </Button>
    </div>
  );
}
