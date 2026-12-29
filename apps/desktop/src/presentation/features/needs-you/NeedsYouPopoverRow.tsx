import { ChevronRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import { destinationOfNeedsYouItem } from "@/domain/needsYou/destinationOfNeedsYouItem";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { Badge } from "@/presentation/components/ui/badge";
import { needsYouGroupIcon } from "@/presentation/features/needs-you/needsYouGroupIcon";
import { needsYouItemWords } from "@/presentation/features/needs-you/needsYouItemWords";
import { useNeedsYouNavigate } from "@/presentation/features/needs-you/useNeedsYouNavigate";
import { cn } from "@/presentation/lib/cn";

type NeedsYouPopoverRowProps = {
  item: NeedsYouItem;
  onOpen: () => void;
};

/** One waiting item in the chooser: icon, words, and a chevron. The whole row opens it. */
export function NeedsYouPopoverRow({ item, onOpen }: NeedsYouPopoverRowProps) {
  const { t } = useTranslation();
  const go = useNeedsYouNavigate();
  const Icon = needsYouGroupIcon(item.group);
  const words = needsYouItemWords(item, t);
  return (
    <button
      type="button"
      className={cn(
        "flex w-full items-center gap-2.5 rounded-lg px-2 py-2 text-left hover:bg-accent-muted",
      )}
      data-testid={`needs-you-row-${item.id}`}
      onClick={() => {
        go(destinationOfNeedsYouItem(item));
        onOpen();
      }}
    >
      <span className="grid size-7 shrink-0 place-items-center rounded-md bg-accent-muted text-accent-brand">
        <Icon className="size-3.5" aria-hidden />
      </span>
      <span className="min-w-0 flex-1">
        <span className="block text-[13px] font-medium text-text-primary">{words.title}</span>
        {words.subtitle ? (
          <span className="block text-[11px] text-text-muted">{words.subtitle}</span>
        ) : null}
      </span>
      {words.badge ? (
        <Badge variant="secondary" className="bg-accent-muted text-accent-brand">
          {words.badge}
        </Badge>
      ) : null}
      <ChevronRight className="size-4 shrink-0 text-text-muted" aria-hidden />
    </button>
  );
}
