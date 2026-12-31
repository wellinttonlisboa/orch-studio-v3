import { CornerDownLeft, Paperclip, Shield } from "lucide-react";
import { type KeyboardEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import type { ContextWindow } from "@/domain/agentRun/contextWindow";
import { mentionAt } from "@/domain/agentSession/mention";
import { Button } from "@/presentation/components/ui/button";
import { ChatComposerField } from "@/presentation/features/chat-ide/ChatComposerField";
import { ChatContextMeter } from "@/presentation/features/chat-ide/ChatContextMeter";
import { ChatMentionPopover } from "@/presentation/features/chat-ide/ChatMentionPopover";
import { ChatModelSelect } from "@/presentation/features/chat-ide/ChatModelSelect";
import {
  type ChatMention,
  useChatMentions,
} from "@/presentation/features/chat-ide/useChatMentions";
import { cn } from "@/presentation/lib/cn";

type ChatComposerProps = {
  projectId: string;
  cardId: string;
  running: boolean;
  waiting: boolean;
  context: ContextWindow | null;
  provider: string;
  modelId: string;
  effort: string;
  onProvider: (slug: string) => void;
  onModel: (modelId: string) => void;
  onEffort: (effort: string) => void;
  onSend: (text: string) => void;
};

function insertToken(text: string, caret: number, token: string): { text: string; caret: number } {
  const query = mentionAt(text, caret);
  if (!query) {
    return { text: `${text}${token} `, caret: text.length + token.length + 1 };
  }
  const next = `${text.slice(0, query.start)}${token} ${text.slice(caret)}`;
  return { text: next, caret: query.start + token.length + 1 };
}

/** Composer of the Chat IDE. */
export function ChatComposer({
  projectId,
  cardId,
  running,
  waiting,
  context,
  provider,
  modelId,
  effort,
  onProvider,
  onModel,
  onEffort,
  onSend,
}: ChatComposerProps) {
  const { t } = useTranslation();
  const { attachedFiles } = useGateways();
  const [text, setText] = useState("");
  const [caret, setCaret] = useState(0);
  const [active, setActive] = useState(0);
  const [closed, setClosed] = useState(false);
  const [tokens, setTokens] = useState<string[]>([]);
  const area = useRef<HTMLDivElement>(null);
  const file = useRef<HTMLInputElement>(null);
  const query = closed ? null : mentionAt(text, caret);
  const rows = useChatMentions(projectId, cardId, query);

  const pick = (row: ChatMention) => {
    const next = insertToken(text, caret, row.token);
    setText(next.text);
    setCaret(next.caret);
    if (row.token.startsWith("@")) {
      setTokens((own) => (own.includes(row.token) ? own : [...own, row.token]));
    }
    setClosed(true);
    area.current?.focus();
  };

  const send = () => {
    const own = text.trim();
    if (!own) {
      return;
    }
    onSend(own);
    setText("");
    setCaret(0);
    setTokens([]);
  };

  const openSign = (sign: "@" | "/") => {
    const next = `${text}${text.endsWith(" ") || text.length === 0 ? "" : " "}${sign}`;
    setText(next);
    setCaret(next.length);
    setClosed(false);
    setActive(0);
    area.current?.focus();
  };

  const onKey = (event: KeyboardEvent<HTMLDivElement>) => {
    if (query && rows.length > 0) {
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setActive((own) => (own + 1) % rows.length);
        return;
      }
      if (event.key === "ArrowUp") {
        event.preventDefault();
        setActive((own) => (own - 1 + rows.length) % rows.length);
        return;
      }
      if (event.key === "Enter") {
        event.preventDefault();
        const row = rows[active] ?? rows[0];
        if (row) {
          pick(row);
        }
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        setClosed(true);
        return;
      }
    }
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      send();
    }
  };

  return (
    <div className="relative shrink-0 border-t border-border-hairline bg-surface-elevated px-3.5 pt-1.5 pb-2">
      <ChatMentionPopover rows={rows} active={active} slash={query?.sign === "/"} onPick={pick} />
      <div className="rounded-[9px] border-[1.5px] border-accent-brand/30 bg-surface-elevated px-2.5 pt-1.5 pb-1.5 shadow-sm">
        <ChatComposerField
          fieldRef={area}
          value={text}
          tokens={tokens}
          caret={caret}
          placeholder={t("chatIde.placeholder")}
          onValue={(next, nextCaret) => {
            setText((own) => {
              if (own !== next) {
                setClosed(false);
                setActive(0);
              }
              return next;
            });
            setCaret(nextCaret);
          }}
          onKeyDown={onKey}
        />
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-1">
            <input
              ref={file}
              type="file"
              className="hidden"
              aria-label={t("chatIde.attach")}
              onChange={async (event) => {
                const picked = event.target.files?.[0];
                if (!picked) {
                  return;
                }
                const read = await attachedFiles.read(picked);
                if (read) {
                  setText((own) => {
                    const next = `${own}${own ? " " : ""}${picked.name}`;
                    setCaret(next.length);
                    return next;
                  });
                }
                event.target.value = "";
              }}
            />
            <Button
              type="button"
              variant="outline"
              size="icon-xs"
              className="h-[22px] w-[22px] rounded-[5px]"
              aria-label={t("chatIde.attach")}
              data-testid="chat-ide-attach"
              onClick={() => file.current?.click()}
            >
              <Paperclip className="size-3" aria-hidden />
            </Button>
            <Button
              type="button"
              variant="outline"
              size="xs"
              className={cn(
                "h-[22px] rounded-[5px] px-1.5 text-[10.5px]",
                query?.sign === "@" && "border-accent-brand/40 bg-accent-muted text-accent-brand",
              )}
              data-testid="chat-ide-files"
              onClick={() => openSign("@")}
            >
              {t("chatIde.files")}
            </Button>
            <Button
              type="button"
              variant="outline"
              size="xs"
              className="h-[22px] rounded-[5px] px-1.5 text-[10.5px]"
              data-testid="chat-ide-commands"
              onClick={() => openSign("/")}
            >
              {t("chatIde.commands")}
            </Button>
            <span className="inline-flex h-[22px] items-center gap-1 rounded-[5px] border border-border-hairline bg-surface-docked px-1.5 text-[10.5px] text-text-muted">
              <Shield className="size-2.5" aria-hidden />
              {waiting ? t("chatIde.approvalChip") : t("ide.request.permission.approval_required")}
            </span>
            <ChatModelSelect
              provider={provider}
              modelId={modelId}
              effort={effort}
              onProvider={onProvider}
              onModel={onModel}
              onEffort={onEffort}
            />
          </div>
          <div className="flex items-center gap-1.5">
            <ChatContextMeter context={context} compact />
            <Button
              type="button"
              size="xs"
              className="h-[23px] px-2 text-[11px]"
              data-testid="chat-ide-send"
              onClick={send}
            >
              <CornerDownLeft className="size-2.5" aria-hidden />
              {running ? t("chatIde.queue") : t("chatIde.send")}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
