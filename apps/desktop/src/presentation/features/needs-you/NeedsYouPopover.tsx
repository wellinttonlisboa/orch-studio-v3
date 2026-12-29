import { ChevronRight, Inbox } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { NEEDS_YOU_GROUPS } from "@/domain/needsYou/needsYouGroup";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { needsYouItemsOfGroup } from "@/domain/needsYou/needsYouItemsOfGroup";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { NeedsYouCountBadge } from "@/presentation/features/needs-you/NeedsYouCountBadge";
import { NeedsYouPopoverRow } from "@/presentation/features/needs-you/NeedsYouPopoverRow";
import { useNeedsYouNavigate } from "@/presentation/features/needs-you/useNeedsYouNavigate";

type NeedsYouPopoverProps = {
  items: NeedsYouItem[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
  children: ReactNode;
};

/** The chooser that opens when more than one kind of thing waits. */
export function NeedsYouPopover({ items, open, onOpenChange, children }: NeedsYouPopoverProps) {
  const { t } = useTranslation();
  const go = useNeedsYouNavigate();
  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent
        side="right"
        align="start"
        sideOffset={10}
        className="w-[400px] rounded-xl border-border-hairline bg-surface-elevated p-0 shadow-lg"
        data-testid="needs-you-popover"
      >
        <div className="flex items-center gap-2 border-b border-border-hairline px-3 py-2.5">
          <Inbox className="size-4 text-accent-brand" aria-hidden />
          <p className="flex-1 text-[13px] font-semibold text-text-primary">
            {t("nav.needsYou.choose")}
          </p>
          <NeedsYouCountBadge count={items.length} />
        </div>
        <div className="max-h-[min(28rem,70vh)] overflow-y-auto px-2 py-2">
          {NEEDS_YOU_GROUPS.map((group) => {
            const rows = needsYouItemsOfGroup(items, group);
            if (rows.length === 0) {
              return null;
            }
            return (
              <section key={group} className="mb-2 last:mb-0">
                <div className="flex items-center justify-between px-2 pb-1 pt-1">
                  <h3 className="text-[10px] font-semibold uppercase tracking-wider text-text-muted">
                    {t(`nav.needsYou.section.${group}`)}
                  </h3>
                  <span className="text-[10px] font-semibold text-text-muted">{rows.length}</span>
                </div>
                {rows.map((item) => (
                  <NeedsYouPopoverRow
                    key={item.id}
                    item={item}
                    onOpen={() => onOpenChange(false)}
                  />
                ))}
              </section>
            );
          })}
        </div>
        <div className="border-t border-border-hairline px-3 py-2">
          <button
            type="button"
            className="inline-flex items-center gap-1 text-[12px] font-medium text-accent-brand hover:underline"
            data-testid="needs-you-open-health"
            onClick={() => {
              go({ type: "healthProblems" });
              onOpenChange(false);
            }}
          >
            {t("nav.needsYou.openHealth")}
            <ChevronRight className="size-3.5" aria-hidden />
          </button>
        </div>
      </PopoverContent>
    </Popover>
  );
}
