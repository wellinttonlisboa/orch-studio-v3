import { Link, useNavigate } from "@tanstack/react-router";
import { Bot, Code, Flag, Search } from "lucide-react";
import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";
import { useAgentInProject } from "@/application/useCases/agentSession/useAgentInProject";
import { useAgentSessions } from "@/application/useCases/agentSession/useAgentSessions";
import { useStartAgentSession } from "@/application/useCases/agentSession/useStartAgentSession";
import { useActionsOfProject } from "@/application/useCases/projectAction/useActionsOfProject";
import { useConversationDefaults } from "@/application/useCases/settings/useConversationDefaults";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { groupSessionsByDay } from "@/domain/agentSession/agentSession";
import { waitingForCopies } from "@/domain/projectAction/projectAction";
import { FIRST_PERMISSION, FIRST_SEPARATE_COPY } from "@/domain/settings/conversationDefaults";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { TrustActionDialog } from "@/presentation/features/actions/TrustActionDialog";
import { ConversationComposer } from "@/presentation/features/sessions/ConversationComposer";
import { SharedFolderChoice } from "@/presentation/features/sessions/SharedFolderChoice";
import { SharedFolderNotice } from "@/presentation/features/sessions/SharedFolderNotice";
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
  const navigate = useNavigate();
  const input = useRef<HTMLTextAreaElement>(null);
  const start = useStartAgentSession(projectId);
  const agents = useDetectedAgents();
  const sessions = useAgentSessions(projectId).data;
  const defaults = useConversationDefaults(projectId);
  const chosen = defaults.data?.inEffect;
  const draft = useMessageDraft();
  const [picked, setPicked] = useState<SessionAgent | null>(null);

  const installed = (agents.data?.agents ?? []).filter((agent) => agent.installed);
  const lastUsed = groupSessionsByDay(sessions ?? [], Date.now())[0]?.sessions[0]?.providerSlug;
  // The CLI of the settings, the one of the last conversation, or any that is here.
  const known =
    [chosen?.provider, lastUsed]
      .map((slug) => installed.find((agent) => agent.kind === slug))
      .find((agent) => agent !== undefined) ?? installed[0];
  const agent = picked ?? {
    providerSlug: known?.kind ?? "",
    permission: chosen?.permission ?? FIRST_PERMISSION,
  };

  // One that only reads cannot undo the work of another.
  const other = useAgentInProject(projectId, null, agent.permission !== "read_only");
  const copies = chosen?.separateCopy ?? FIRST_SEPARATE_COPY;
  const [wantsCopy, setWantsCopy] = useState(true);
  const separateCopy = other !== null && (copies === "ask" ? wantsCopy : copies === "always");

  // The copy is prepared before the agent begins, and what nobody let run would stop it there.
  const unread = waitingForCopies(useActionsOfProject(projectId));
  const [reading, setReading] = useState(false);
  const send = () => (separateCopy && unread.length > 0 ? setReading(true) : begin());

  const begin = () =>
    start.mutate(
      { message: draft.message(), agent, separateCopy },
      {
        onSuccess: ({ id }) => navigate({ to: "/sessions/$sessionId", params: { sessionId: id } }),
      },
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
          {agents.data && installed.length === 0 ? (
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
          {other && copies === "ask" ? (
            <SharedFolderChoice agent={other} separateCopy={wantsCopy} onChange={setWantsCopy} />
          ) : null}
          {other && copies === "never" ? <SharedFolderNotice agent={other} /> : null}
          <TrustActionDialog
            projectId={projectId}
            action={reading ? (unread[0] ?? null) : null}
            onTrusted={() => {
              // The others come one after the other, as the list is read again.
              if (unread.length <= 1) {
                setReading(false);
                begin();
              }
            }}
            onCancel={() => setReading(false)}
          />
          <ConversationComposer
            projectId={projectId}
            draft={draft}
            agent={agent}
            onAgentChange={setPicked}
            placeholder={t("sessions.firstMessage")}
            sendLabel={t("sessions.start")}
            ready={!start.isPending && !defaults.isPending}
            onSend={send}
            inputRef={input}
          />
        </div>
      </div>
    </section>
  );
}
