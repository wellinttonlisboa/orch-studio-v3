import { Link } from "@tanstack/react-router";
import { ArrowUp } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { Project } from "@/domain/project/project";
import { Button } from "@/presentation/components/ui/button";
import { AgentPicker } from "@/presentation/features/sessions/AgentPicker";
import { ConversationPlace } from "@/presentation/features/sessions/ConversationPlace";
import { useConversationStart } from "@/presentation/features/sessions/useConversationStart";

type QuickAskProps = {
  project: Project;
  /** Makes the project the one in use. */
  activate: () => Promise<void>;
};

/** Begins a conversation with the agent of a project, from outside of it. */
export function QuickAsk({ project, activate }: QuickAskProps) {
  const { t } = useTranslation();
  const [text, setText] = useState("");
  const [picking, setPicking] = useState(false);
  const { agent, setAgent, hasNoCli, ready, send, place } = useConversationStart(
    project.id,
    () => ({ content: text.trim(), attachments: [] }),
  );
  const words = t("projects.ask.placeholder", { project: project.displayName });
  const canSend = ready && !hasNoCli && text.trim() !== "";
  const submit = async () => {
    if (canSend) {
      await activate();
      send();
    }
  };
  if (hasNoCli) {
    return (
      <p className="px-2.5 py-2 text-[13px] text-text-secondary">
        {t("sessions.noCliTitle")}{" "}
        <Link to="/agents" className="text-primary hover:underline">
          {t("sessions.noCliAction")}
        </Link>
      </p>
    );
  }
  return (
    <form
      className="space-y-2"
      onSubmit={(event) => {
        event.preventDefault();
        void submit();
      }}
    >
      <div className="rounded-[10px] border border-border-subtle bg-surface-docked p-2 pl-3 transition-[border-color,box-shadow] has-[textarea:focus-visible]:border-ring has-[textarea:focus-visible]:ring-[3px] has-[textarea:focus-visible]:ring-ring/30">
        <textarea
          className="block field-sizing-content max-h-40 min-h-6 w-full resize-none bg-transparent text-[13px] leading-5 outline-none placeholder:text-text-muted"
          rows={1}
          value={text}
          placeholder={words}
          aria-label={words}
          data-testid="project-ask"
          onChange={(event) => setText(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              void submit();
            }
          }}
        />
        <div className="flex items-center justify-between gap-2 pt-1.5">
          <AgentPicker
            value={agent.providerSlug}
            onChange={(providerSlug) => setAgent({ ...agent, providerSlug })}
            open={picking}
            onOpenChange={setPicking}
          />
          <Button type="submit" size="icon-sm" disabled={!canSend} aria-label={t("sessions.start")}>
            <ArrowUp aria-hidden />
          </Button>
        </div>
      </div>
      <ConversationPlace place={place} />
    </form>
  );
}
