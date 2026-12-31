import { Pencil, X } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { CardFollowUp } from "@/domain/chatIde/cardFollowUp";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";

type ChatFollowUpQueueProps = {
  items: CardFollowUp[];
  onRewrite: (id: string, content: string) => void;
  onRemove: (id: string) => void;
};

/** Messages that wait, in the order they will go. */
export function ChatFollowUpQueue({ items, onRewrite, onRemove }: ChatFollowUpQueueProps) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState<string | null>(null);
  const [text, setText] = useState("");
  if (items.length === 0) {
    return null;
  }
  return (
    <ol className="flex flex-col gap-1" data-testid="chat-ide-queue">
      {items.map((item, place) => (
        <li
          key={item.id}
          className="flex items-start gap-1.5 rounded-md border border-border-hairline bg-surface-docked px-2 py-1 text-[11px]"
          data-testid={`chat-ide-queue-${place}`}
        >
          <span className="font-mono text-text-faint">{place + 1}</span>
          {editing === item.id ? (
            <Textarea
              value={text}
              aria-label={t("chatIde.followUpEdit")}
              className="min-h-10 flex-1 text-[11px]"
              onChange={(event) => setText(event.target.value)}
              onBlur={() => {
                onRewrite(item.id, text);
                setEditing(null);
              }}
            />
          ) : (
            <span className="min-w-0 flex-1">{item.content}</span>
          )}
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            aria-label={t("chatIde.followUpEdit")}
            onClick={() => {
              setEditing(item.id);
              setText(item.content);
            }}
          >
            <Pencil className="size-3" aria-hidden />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            aria-label={t("chatIde.followUpRemove")}
            onClick={() => onRemove(item.id)}
          >
            <X className="size-3" aria-hidden />
          </Button>
        </li>
      ))}
    </ol>
  );
}
