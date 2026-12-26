import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  useSendSideChatMessage,
  useSideChatMessages,
} from "@/application/useCases/sessionDurable/useSideChat";
import { Button } from "@/presentation/components/ui/button";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";
import { Textarea } from "@/presentation/components/ui/textarea";

type SessionSideChatPanelProps = {
  sessionId: string;
  open: boolean;
};

export function SessionSideChatPanel({ sessionId, open }: SessionSideChatPanelProps) {
  const { t } = useTranslation();
  const messagesQuery = useSideChatMessages(sessionId, open);
  const sendMessage = useSendSideChatMessage(sessionId);
  const [draft, setDraft] = useState("");

  if (!open) {
    return null;
  }

  const onSend = async () => {
    const content = draft.trim();
    if (!content) {
      return;
    }
    await sendMessage.mutateAsync(content);
    setDraft("");
  };

  return (
    <aside
      className="flex min-h-[20rem] flex-col rounded-md border border-border-hairline bg-surface-2"
      data-testid="session-side-chat-panel"
    >
      <header className="border-b border-border-hairline px-3 py-2 text-sm font-medium">
        {t("sessions.sideChat.title")}
      </header>
      <ScrollArea className="flex-1 p-3">
        <ul className="space-y-2">
          {(messagesQuery.data ?? []).map((message, index) => (
            <li
              // biome-ignore lint/suspicious/noArrayIndexKey: disambiguate duplicate role/timestamp rows
              key={`${message.role}-${message.createdAtUnixMs}-${index}`}
              className="rounded-md border border-border-hairline bg-surface-0 p-2"
            >
              <p className="text-[10px] font-semibold uppercase text-text-muted">
                {t(`sessions.role.${message.role}`, { defaultValue: message.role })}
              </p>
              <pre className="mt-1 whitespace-pre-wrap font-mono text-xs">{message.content}</pre>
            </li>
          ))}
        </ul>
      </ScrollArea>
      <footer className="space-y-2 border-t border-border-hairline p-3">
        <Textarea
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          rows={3}
          placeholder={t("sessions.sideChat.placeholder")}
          data-testid="session-side-chat-composer"
        />
        <Button
          type="button"
          size="sm"
          disabled={sendMessage.isPending || !draft.trim()}
          onClick={() => void onSend()}
        >
          {t("sessions.sideChat.send")}
        </Button>
      </footer>
    </aside>
  );
}
