import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  CHAT_MENTION_ICONS,
  type ChatMention,
} from "@/presentation/features/chat-ide/useChatMentions";
import { cn } from "@/presentation/lib/cn";

type ChatMentionPopoverProps = {
  rows: ChatMention[];
  active: number;
  slash: boolean;
  onPick: (row: ChatMention) => void;
};

/** @ mention or / command list. */
export function ChatMentionPopover({ rows, active, slash, onPick }: ChatMentionPopoverProps) {
  const { t } = useTranslation();
  if (rows.length === 0) {
    return null;
  }
  return (
    <div
      className="absolute bottom-[78px] left-40 z-20 flex max-h-[min(240px,40vh)] w-[356px] flex-col overflow-hidden rounded-lg border border-border-subtle bg-surface-elevated shadow-lg"
      data-testid="chat-ide-mention"
      role="listbox"
      aria-label={slash ? t("chatIde.commands") : t("chatIde.mentionTitle")}
    >
      <div className="flex items-center justify-between border-b border-border-hairline bg-surface-docked px-2.5 py-1 text-[9.5px] font-semibold tracking-wide text-text-muted uppercase">
        <span>{slash ? t("chatIde.commands") : t("chatIde.mentionTitle")}</span>
        <span className="font-mono normal-case">{t("chatIde.mentionKeys")}</span>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto">
        {rows.map((row, index) => {
          const Icon = CHAT_MENTION_ICONS[row.icon];
          return (
            <Button
              key={row.key}
              type="button"
              variant="ghost"
              role="option"
              aria-selected={index === active}
              className={cn(
                "h-auto w-full justify-between gap-2 rounded-none px-2.5 py-1 text-[11px] font-normal",
                index === active && "bg-accent-muted",
              )}
              onMouseDown={(event) => {
                event.preventDefault();
                onPick(row);
              }}
            >
              <span className="flex min-w-0 items-center gap-1.5">
                <Icon className="size-3" aria-hidden />
                <span className="min-w-0 text-left">
                  <span
                    className={cn(
                      "block truncate font-semibold text-text-primary",
                      index === active && "text-accent-brand",
                    )}
                  >
                    {row.label}
                  </span>
                  <span className="block truncate font-mono text-[9.5px] text-text-faint">
                    {row.path}
                  </span>
                </span>
              </span>
              {row.badge ? (
                <span className="shrink-0 rounded border border-border-hairline bg-surface-docked px-1 font-mono text-[9.5px] text-text-muted">
                  {row.badge}
                </span>
              ) : null}
            </Button>
          );
        })}
      </div>
      <div className="flex items-center justify-between border-t border-border-hairline bg-surface-canvas px-2.5 py-1 text-[9.5px] text-text-faint">
        <span>{t("chatIde.mentionFooter")}</span>
        <span>{t("chatIde.esc")}</span>
      </div>
    </div>
  );
}
