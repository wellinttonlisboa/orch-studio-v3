import { ChevronDown, Inbox } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { NEEDS_YOU_GROUPS } from "@/domain/needsYou/needsYouGroup";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { needsYouItemsOfGroup } from "@/domain/needsYou/needsYouItemsOfGroup";
import { NeedsYouCountBadge } from "@/presentation/features/needs-you/NeedsYouCountBadge";
import { NeedsYouSourceRow } from "@/presentation/features/needs-you/NeedsYouSourceRow";
import { cn } from "@/presentation/lib/cn";

type NeedsYouExpandedCardProps = {
  items: NeedsYouItem[];
  total: number;
  loading: boolean;
};

/** The Needs you card of the expanded sidebar. */
export function NeedsYouExpandedCard({ items, total, loading }: NeedsYouExpandedCardProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(true);
  const idle = total === 0 || loading;

  const header = (
    <button
      type="button"
      className="flex w-full items-center gap-2 px-2.5 py-2 text-left"
      data-testid="needs-you-header"
      aria-expanded={open}
      disabled={loading}
      onClick={() => {
        if (loading) {
          return;
        }
        setOpen((value) => !value);
      }}
    >
      <Inbox className={cn("size-4", idle ? "text-text-muted" : "text-accent-brand")} aria-hidden />
      <span className="flex-1 text-[13px] font-semibold text-text-primary">
        {t("nav.needsYou")}
      </span>
      {total > 0 ? <NeedsYouCountBadge count={total} /> : null}
      <ChevronDown
        className={cn("size-4 text-text-muted transition-transform", !open && "-rotate-90")}
        aria-hidden
      />
    </button>
  );

  return (
    <div
      className="mx-2 my-2 overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated"
      data-testid="needs-you-card"
    >
      {header}
      {open ? (
        <div className="border-t border-border-hairline px-1 py-1">
          {total === 0 ? (
            <p className="px-2 py-1.5 text-[11px] text-text-muted">{t("nav.needsYou.caughtUp")}</p>
          ) : (
            NEEDS_YOU_GROUPS.map((group) => {
              const rows = needsYouItemsOfGroup(items, group);
              return rows.length > 0 ? (
                <NeedsYouSourceRow key={group} group={group} items={rows} />
              ) : null;
            })
          )}
        </div>
      ) : null}
    </div>
  );
}
