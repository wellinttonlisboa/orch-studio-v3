import { Link } from "@tanstack/react-router";
import { Bot, Code, Flag, Search } from "lucide-react";
import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { ConversationComposer } from "@/presentation/features/sessions/ConversationComposer";
import { ConversationPlace } from "@/presentation/features/sessions/ConversationPlace";
import { useConversationStart } from "@/presentation/features/sessions/useConversationStart";
import { useMessageDraft } from "@/presentation/features/sessions/useMessageDraft";

const SUGGESTIONS = [
  { id: "understand", icon: Search },
  { id: "adjust", icon: Code },
  { id: "plan", icon: Flag },
] as const;

type NewConversationProps = {
  projectId: string;
  projectName: string;
};

/** The first message begins the conversation: there is nothing to fill in before. */
export function NewConversation({ projectId, projectName }: NewConversationProps) {
  const { t } = useTranslation();
  const input = useRef<HTMLTextAreaElement>(null);
  const draft = useMessageDraft();
  const { agent, setAgent, hasNoCli, ready, send, place } = useConversationStart(
    projectId,
    draft.message,
  );

  return (
    <section
      className="flex min-w-0 flex-1 flex-col bg-surface-canvas"
      data-testid="sessions-new-page"
    >
      <header className="flex h-[52px] shrink-0 items-center border-b border-border-hairline px-[18px]">
        <h1 className="text-base font-semibold">{t("sessions.new")}</h1>
      </header>
      <div className="flex min-h-0 flex-1 flex-col overflow-y-auto p-6">
        <div className="m-auto w-full max-w-[800px] space-y-4">
          <div className="space-y-1.5 text-center">
            <h2 className="text-[22px] font-semibold tracking-tight">
              {t("sessions.newTitle", { project: projectName })}
            </h2>
            <p className="text-sm text-text-secondary">{t("sessions.newText")}</p>
          </div>
          {hasNoCli ? (
            <Notice
              icon={Bot}
              tone="you"
              title={t("sessions.noCliTitle")}
              actions={
                <Button asChild size="sm">
                  <Link to="/agents">{t("sessions.noCliAction")}</Link>
                </Button>
              }
            >
              {t("sessions.noCliText")}
            </Notice>
          ) : null}
          <div className="grid gap-2.5 sm:grid-cols-3">
            {SUGGESTIONS.map(({ id, icon: Icon }) => (
              <button
                key={id}
                type="button"
                className="flex items-start gap-3 rounded-xl border border-border-hairline bg-surface-elevated px-4 py-3.5 text-left hover:border-accent-brand/60"
                onClick={() => {
                  draft.setText(t(`sessions.suggestion.${id}.message`));
                  input.current?.focus();
                }}
              >
                <Icon className="mt-0.5 size-4 shrink-0 text-accent-brand-bright" aria-hidden />
                <span>
                  <span className="block text-sm font-semibold">
                    {t(`sessions.suggestion.${id}.title`)}
                  </span>
                  <span className="block text-[13px] text-text-secondary">
                    {t(`sessions.suggestion.${id}.text`)}
                  </span>
                </span>
              </button>
            ))}
          </div>
          <ConversationPlace place={place} />
          <ConversationComposer
            projectId={projectId}
            draft={draft}
            agent={agent}
            onAgentChange={setAgent}
            placeholder={t("sessions.firstMessage")}
            sendLabel={t("sessions.start")}
            ready={ready}
            onSend={send}
            inputRef={input}
          />
        </div>
      </div>
    </section>
  );
}
