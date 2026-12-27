import type { KeyboardEvent, ReactNode, Ref } from "react";
import { useTranslation } from "react-i18next";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";
import { Button } from "@/presentation/components/ui/button";
import { AgentPicker } from "@/presentation/features/sessions/AgentPicker";
import { PermissionPicker } from "@/presentation/features/sessions/PermissionPicker";

type ConversationComposerProps = {
  message: string;
  onMessageChange: (message: string) => void;
  agent: SessionAgent;
  onAgentChange: (agent: SessionAgent) => void;
  placeholder: string;
  sendLabel: string;
  /** Whether a message may go now. */
  ready: boolean;
  onSend: () => void;
  /** How full the memory of the agent is. */
  meter?: ReactNode;
  inputRef?: Ref<HTMLTextAreaElement>;
};

/** Where the person writes, and picks who answers and what it may do. */
export function ConversationComposer({
  message,
  onMessageChange,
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
  const sends = ready && message.trim() !== "" && agent.providerSlug !== "";
  const sendOnEnter = (event: KeyboardEvent) => {
    // Enter may also end the writing of an accent or of a character.
    if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) {
      return;
    }
    event.preventDefault();
    if (sends) {
      onSend();
    }
  };
  return (
    <form
      className="rounded-2xl border border-border-subtle bg-surface-elevated p-3 focus-within:border-accent-brand/60"
      onSubmit={(event) => {
        event.preventDefault();
        if (sends) {
          onSend();
        }
      }}
    >
      <textarea
        ref={inputRef}
        className="field-sizing-content block max-h-60 min-h-12 w-full resize-none bg-transparent px-1 pt-0.5 text-sm leading-[21px] outline-none placeholder:text-text-muted"
        aria-label={t("sessions.message")}
        title={t("sessions.sendHint")}
        placeholder={placeholder}
        value={message}
        data-testid="sessions-composer"
        onChange={(event) => onMessageChange(event.target.value)}
        onKeyDown={sendOnEnter}
      />
      <div className="mt-2 flex flex-wrap items-center gap-2">
        <AgentPicker
          value={agent.providerSlug}
          onChange={(providerSlug) => onAgentChange({ ...agent, providerSlug })}
        />
        <PermissionPicker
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
    </form>
  );
}
