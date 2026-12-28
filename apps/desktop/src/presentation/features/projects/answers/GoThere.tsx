import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { Button } from "@/presentation/components/ui/button";
import { lookOf } from "@/presentation/features/notifications/attentionLook";
import { useOpenAttentionItem } from "@/presentation/features/notifications/useOpenAttentionItem";

type GoThereProps = {
  item: AttentionItem;
  /** Whether going there is the only way to answer. */
  main?: boolean;
  /** The ways to answer from here. */
  children?: ReactNode;
};

/** The way to where everything about it is, and the answers beside it. */
export function GoThere({ item, main = false, children }: GoThereProps) {
  const { t } = useTranslation();
  const open = useOpenAttentionItem();
  const label = main
    ? t(`home.needs.action.${lookOf(item).action}`)
    : t(item.cardId ? "projects.answers.openCard" : "projects.answers.openConversation");
  return (
    <footer className="flex flex-1 flex-wrap items-center gap-2">
      <Button
        type="button"
        size="sm"
        variant={main ? "docked" : "ghost"}
        className={main ? "ml-auto text-xs" : "-ml-1 mr-auto px-2 text-xs"}
        onClick={() => open(item)}
      >
        {label}
      </Button>
      {children}
    </footer>
  );
}
