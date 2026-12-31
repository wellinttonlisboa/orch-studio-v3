import { AtSign, Paperclip } from "lucide-react";
import { type ReactNode, type RefObject, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";
import { useSeesImages } from "@/application/useCases/agent/useSeesImages";
import { AccessPicker } from "@/presentation/components/common/AccessPicker";
import { Button } from "@/presentation/components/ui/button";
import { AgentPicker } from "@/presentation/features/sessions/AgentPicker";
import { AttachmentNotices } from "@/presentation/features/sessions/AttachmentNotices";
import { DraftAttachments } from "@/presentation/features/sessions/DraftAttachments";
import { MessageInput } from "@/presentation/features/sessions/MessageInput";
import { useDroppedFiles } from "@/presentation/features/sessions/useDroppedFiles";
import type { MessageDraft } from "@/presentation/features/sessions/useMessageDraft";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useMessageInboxStore } from "@/stores/messageInboxStore";

type ConversationComposerProps = {
  projectId: string;
  /** The conversation, when it already began. */
  sessionId?: string;
  draft: MessageDraft;
  agent: SessionAgent;
  onAgentChange: (agent: SessionAgent) => void;
  placeholder: string;
  sendLabel: string;
  /** Whether a message may go now. */
  ready: boolean;
  onSend: () => void;
  /** How full the memory of the agent is. */
  meter?: ReactNode;
  inputRef?: RefObject<HTMLTextAreaElement | null>;
};

/** Where the person writes, and picks who answers and what it may do. */
export function ConversationComposer({
  projectId,
  sessionId,
  draft,
  agent,
  onAgentChange,
  placeholder,
  sendLabel,
  ready,
  onSend,
  meter,
  inputRef,
}: ConversationComposerProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const seesImages = useSeesImages(agent.providerSlug);
  const ownInput = useRef<HTMLTextAreaElement>(null);
  const input = inputRef ?? ownInput;
  const files = useRef<HTMLInputElement>(null);
  const [picking, setPicking] = useState(false);
  const dropping = useDroppedFiles(draft.addFiles);

  const { waiting, setOpen, empty } = useMessageInboxStore();
  useEffect(() => {
    setOpen(true);
    return () => setOpen(false);
  }, [setOpen]);
  const { add } = draft;
  useEffect(() => {
    if (waiting.length > 0) {
      add(waiting);
      empty();
    }
  }, [add, empty, waiting]);

  const sends = ready && draft.ready && draft.text.trim() !== "" && agent.providerSlug !== "";
  const send = () => {
    if (sends) {
      onSend();
    }
  };
  /** Writes an `@` where the caret is, which opens the menu. */
  const mention = () => {
    const box = input.current;
    if (!box) {
      return;
    }
    box.focus();
    const { selectionStart: start, selectionEnd: end, value } = box;
    const sign = start > 0 && !/\s/.test(value[start - 1] ?? "") ? " @" : "@";
    // As if it was typed, so that the menu opens.
    box.setRangeText(sign, start, end, "end");
    box.dispatchEvent(new Event("input", { bubbles: true }));
  };
  return (
    <div className="shrink-0 space-y-2">
      <AttachmentNotices
        draft={draft}
        blind={seesImages ? null : cliName(agent.providerSlug)}
        onPickAgent={() => setPicking(true)}
      />
      <form
        className="relative rounded-2xl border border-border-subtle bg-surface-elevated p-3 focus-within:border-accent-brand/60"
        onSubmit={(event) => {
          event.preventDefault();
          send();
        }}
      >
        <DraftAttachments draft={draft} />
        <MessageInput
          projectId={projectId}
          sessionId={sessionId}
          draft={draft}
          placeholder={placeholder}
          onSend={send}
          inputRef={input}
        />
        <div className="mt-2 flex flex-wrap items-center gap-2">
          <div className="flex items-center">
            <Button
              type="button"
              size="icon-sm"
              variant="ghost"
              aria-label={t("sessions.attach.files.pick")}
              title={t("sessions.attach.files.pick")}
              onClick={() => files.current?.click()}
            >
              <Paperclip aria-hidden />
            </Button>
            <Button
              type="button"
              size="icon-sm"
              variant="ghost"
              aria-label={t("sessions.attach.mention")}
              title={t("sessions.attach.mention")}
              onClick={mention}
            >
              <AtSign aria-hidden />
            </Button>
          </div>
          <input
            ref={files}
            type="file"
            multiple
            hidden
            data-testid="attach-files"
            onChange={(event) => {
              draft.addFiles([...(event.target.files ?? [])]);
              // The same file can be picked again.
              event.target.value = "";
            }}
          />
          <AgentPicker
            value={agent.providerSlug}
            onChange={(providerSlug) => onAgentChange({ ...agent, providerSlug })}
            open={picking}
            onOpenChange={setPicking}
          />
          <AccessPicker
            described
            value={agent.permission}
            onChange={(permission) => onAgentChange({ ...agent, permission })}
          />
          <div className="ml-auto flex items-center gap-1.5">
            {meter}
            <Button type="submit" size="sm" disabled={!sends}>
              {sendLabel}
            </Button>
          </div>
        </div>
        {dropping ? (
          <div
            className="pointer-events-none absolute inset-0 z-10 flex items-center justify-center gap-2 rounded-2xl border border-dashed border-accent-brand bg-surface-elevated/95 text-sm font-semibold text-accent-brand-bright"
            data-testid="drop-files"
          >
            <Paperclip className="size-4" aria-hidden />
            {t("sessions.attach.drop")}
          </div>
        ) : null}
      </form>
    </div>
  );
}
