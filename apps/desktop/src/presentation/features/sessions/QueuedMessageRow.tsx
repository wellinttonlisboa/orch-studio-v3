import { GripVertical, Paperclip, Pencil, X } from "lucide-react";
import { type DragEvent, type KeyboardEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type { QueueChange, QueuedMessage } from "@/domain/agentSession/queuedMessage";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";
import { cn } from "@/presentation/lib/cn";

type QueuedMessageRowProps = {
  message: QueuedMessage;
  /** From zero. */
  place: number;
  dragged: boolean;
  busy: boolean;
  onDrag: (id: string | null) => void;
  onDrop: (event: DragEvent) => void;
  onMove: (place: number) => void;
  onChange: (change: QueueChange) => void;
};

/** A message that waits, and what can still be done with it. */
export function QueuedMessageRow({
  message,
  place,
  dragged,
  busy,
  onDrag,
  onDrop,
  onMove,
  onChange,
}: QueuedMessageRowProps) {
  const { t } = useTranslation();
  const [text, setText] = useState<string | null>(null);
  const number = place + 1;
  const attached = message.attachments.length;
  const onlyImages = message.attachments.every((own) => own.type === "image");
  if (text !== null) {
    const save = () => {
      onChange({ type: "rewrite", id: message.id, content: text });
      setText(null);
    };
    return (
      <li className="space-y-2 border-b border-border-hairline p-2.5 last:border-b-0">
        <Textarea
          autoFocus
          aria-label={t("sessions.queue.editing", { number })}
          className="max-h-40 min-h-10 text-[13px]"
          value={text}
          onChange={(event) => setText(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape") {
              setText(null);
            }
          }}
        />
        <div className="flex justify-end gap-1.5">
          <Button size="xs" variant="ghost" onClick={() => setText(null)}>
            {t("common.cancel")}
          </Button>
          <Button size="xs" variant="outline" disabled={text.trim() === ""} onClick={save}>
            {t("sessions.queue.save")}
          </Button>
        </div>
      </li>
    );
  }
  const moveWithKeys = (event: KeyboardEvent) => {
    const step = { ArrowUp: -1, ArrowDown: 1 }[event.key];
    if (step) {
      event.preventDefault();
      onMove(place + step);
    }
  };
  return (
    <li
      draggable
      className={cn(
        "flex min-h-10 flex-wrap items-center gap-x-1.5 border-b border-border-hairline py-1 pr-1.5 pl-1 last:border-b-0",
        dragged && "opacity-50",
      )}
      onDragStart={(event) => {
        event.dataTransfer.effectAllowed = "move";
        onDrag(message.id);
      }}
      onDragEnd={() => onDrag(null)}
      onDragOver={(event) => event.preventDefault()}
      onDrop={onDrop}
    >
      <div className="flex min-w-48 flex-1 items-center gap-1.5">
        <Button
          size="icon-xs"
          variant="ghost"
          className="cursor-grab text-text-muted"
          aria-label={t("sessions.queue.move", { number })}
          title={t("sessions.queue.moveHint")}
          onKeyDown={moveWithKeys}
        >
          <GripVertical aria-hidden />
        </Button>
        <span className="w-4 shrink-0 font-mono text-xs text-text-muted tabular-nums">
          {number}
        </span>
        <span className="min-w-0 flex-1 truncate text-[13px]" title={message.content}>
          {message.content}
        </span>
        {attached > 0 ? (
          <span className="flex shrink-0 items-center gap-1 text-xs text-text-secondary">
            <Paperclip className="size-3" aria-hidden />
            {t(onlyImages ? "sessions.attach.images" : "sessions.attach.count", {
              count: attached,
            })}
          </span>
        ) : null}
      </div>
      <div className="ml-auto flex items-center gap-0.5">
        <Button
          size="xs"
          variant="ghost"
          disabled={busy}
          title={t("sessions.queue.sendHint")}
          onClick={() => onChange({ type: "send", id: message.id })}
        >
          {t("sessions.queue.send")}
        </Button>
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={t("sessions.queue.edit", { number })}
          onClick={() => setText(message.content)}
        >
          <Pencil aria-hidden />
        </Button>
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={t("sessions.queue.remove", { number })}
          onClick={() => onChange({ type: "remove", id: message.id })}
        >
          <X aria-hidden />
        </Button>
      </div>
    </li>
  );
}
