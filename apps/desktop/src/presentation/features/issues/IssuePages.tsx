import { ChevronLeft, ChevronRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";

type IssuePagesProps = {
  /** From zero. */
  page: number;
  total: number;
  pageSize: number;
  onChange: (page: number) => void;
};

/** Goes through a list that does not fit in a page. */
export function IssuePages({ page, total, pageSize, onChange }: IssuePagesProps) {
  const { t } = useTranslation();
  const pages = Math.ceil(total / Math.max(1, pageSize));
  if (pages <= 1) {
    return null;
  }
  return (
    <nav className="flex items-center justify-end gap-2" aria-label={t("issues.pages.label")}>
      <span className="text-[13px] text-text-muted">
        {t("issues.pages.at", { page: page + 1, pages })}
      </span>
      <Button
        type="button"
        size="icon-sm"
        variant="outline"
        aria-label={t("issues.pages.before")}
        disabled={page === 0}
        onClick={() => onChange(page - 1)}
      >
        <ChevronLeft aria-hidden />
      </Button>
      <Button
        type="button"
        size="icon-sm"
        variant="outline"
        aria-label={t("issues.pages.next")}
        disabled={page + 1 >= pages}
        onClick={() => onChange(page + 1)}
      >
        <ChevronRight aria-hidden />
      </Button>
    </nav>
  );
}
