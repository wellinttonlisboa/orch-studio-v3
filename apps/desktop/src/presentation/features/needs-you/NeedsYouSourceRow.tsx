import type { TFunction } from "i18next";
import { ChevronRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { NeedsYouGroup } from "@/domain/needsYou/needsYouGroup";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { resolveNeedsYouDestination } from "@/domain/needsYou/resolveNeedsYouDestination";
import { needsYouGroupIcon } from "@/presentation/features/needs-you/needsYouGroupIcon";
import { useNeedsYouNavigate } from "@/presentation/features/needs-you/useNeedsYouNavigate";

type NeedsYouSourceRowProps = {
  group: NeedsYouGroup;
  items: NeedsYouItem[];
};

function sourceWords(group: NeedsYouGroup, count: number, t: TFunction) {
  switch (group) {
    case "health":
      return {
        title: t("nav.needsYou.doctorIssues", { count }),
        link: t("nav.needsYou.healthLink"),
      };
    case "board":
      return { title: t("nav.needsYou.boardItems", { count }), link: t("nav.board") };
    case "conversations":
      return { title: t("nav.needsYou.blockingQuestions", { count }), link: t("nav.board") };
    case "attention":
      return { title: t("nav.needsYou.attentionQueue", { count }), link: t("nav.home") };
    case "permissions":
      return {
        title: t("nav.needsYou.interactiveApprovals", { count }),
        link: t("nav.needsYou.permissionsLink"),
      };
    case "worktree":
      return { title: t("nav.needsYou.worktreeAsks", { count }), link: t("nav.board") };
  }
}

/** One source of waiting items in the expanded card. The whole row opens it. */
export function NeedsYouSourceRow({ group, items }: NeedsYouSourceRowProps) {
  const { t } = useTranslation();
  const go = useNeedsYouNavigate();
  const Icon = needsYouGroupIcon(group);
  const words = sourceWords(group, items.length, t);
  return (
    <button
      type="button"
      className="flex w-full items-start gap-2 rounded-lg px-2 py-2 text-left hover:bg-accent-muted"
      data-testid={`needs-you-source-${group}`}
      onClick={() => go(resolveNeedsYouDestination(items, false))}
    >
      <span className="mt-0.5 grid size-7 shrink-0 place-items-center rounded-full bg-accent-muted text-accent-brand">
        <Icon className="size-3.5" aria-hidden />
      </span>
      <span className="min-w-0 flex-1">
        <span className="block text-[12px] leading-4 text-text-secondary">{words.title}</span>
        <span className="mt-0.5 block text-[12px] font-medium text-accent-brand">{words.link}</span>
      </span>
      <ChevronRight className="mt-1 size-3.5 shrink-0 text-text-muted" aria-hidden />
    </button>
  );
}
