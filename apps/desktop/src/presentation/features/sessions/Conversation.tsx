import { Link } from "@tanstack/react-router";
import {
  Bot,
  Brain,
  FileDiff,
  FolderTree,
  GitMerge,
  Info,
  MessageSquareShare,
  NotebookPen,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";
import { useAnswerAgentRequest } from "@/application/useCases/agentRun/useAnswerAgentRequest";
import { useFollowedRun } from "@/application/useCases/agentRun/useFollowedRun";
import { useRunOutput } from "@/application/useCases/agentRun/useRunOutput";
import { useAgentInProject } from "@/application/useCases/agentSession/useAgentInProject";
import { useAgentSession } from "@/application/useCases/agentSession/useAgentSession";
import { useAgentSessionRuns } from "@/application/useCases/agentSession/useAgentSessionRuns";
import { useChangeMessageQueue } from "@/application/useCases/agentSession/useChangeMessageQueue";
import { useLearnFromConversation } from "@/application/useCases/agentSession/useLearnFromConversation";
import { useSendAgentSessionMessage } from "@/application/useCases/agentSession/useSendAgentSessionMessage";
import { useSessionCopyChanges } from "@/application/useCases/agentSession/useSessionCopyChanges";
import { useSumUpAgentSession } from "@/application/useCases/agentSession/useSumUpAgentSession";
import { useWriteHandOff } from "@/application/useCases/agentSession/useWriteHandOff";
import { useMemoryProposals } from "@/application/useCases/knowledge/useMemoryProposals";
import { sumUsage, waitsForPerson } from "@/domain/agentRun/agentRun";
import { asChangedFile, changedFiles } from "@/domain/agentRun/agentRunTimeline";
import { type ContextReading, currentContext } from "@/domain/agentRun/contextWindow";
import { handOffSummary, sessionState, sessionTurns } from "@/domain/agentSession/agentSession";
import type { GoOn } from "@/presentation/components/agent-run/RunLimit";
import { RunTimeline } from "@/presentation/components/agent-run/RunTimeline";
import { ChangesTab } from "@/presentation/components/side-panel/ChangesTab";
import { FilesTab } from "@/presentation/components/side-panel/FilesTab";
import { SidePanel } from "@/presentation/components/side-panel/SidePanel";
import { SubagentsTab } from "@/presentation/components/side-panel/SubagentsTab";
import { useShowInSidePanel } from "@/presentation/components/side-panel/useShowInSidePanel";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { ContextMeter } from "@/presentation/features/sessions/ContextMeter";
import { ContextNotice } from "@/presentation/features/sessions/ContextNotice";
import { ConversationComposer } from "@/presentation/features/sessions/ConversationComposer";
import { ConversationCopy } from "@/presentation/features/sessions/ConversationCopy";
import { ConversationHeader } from "@/presentation/features/sessions/ConversationHeader";
import { ConversationInspector } from "@/presentation/features/sessions/ConversationInspector";
import { ConversationNotes } from "@/presentation/features/sessions/ConversationNotes";
import type { ConversationContext } from "@/presentation/features/sessions/conversationContext";
import { EndedTurn } from "@/presentation/features/sessions/EndedTurn";
import { HandOffDialog } from "@/presentation/features/sessions/HandOffDialog";
import { LearnedNotice } from "@/presentation/features/sessions/LearnedNotice";
import { MemoryPane } from "@/presentation/features/sessions/MemoryPane";
import { MessageQueue } from "@/presentation/features/sessions/MessageQueue";
import { CopyMergeView } from "@/presentation/features/sessions/merge/CopyMergeView";
import { RecalledKnowledge } from "@/presentation/features/sessions/RecalledKnowledge";
import { SentAttachments } from "@/presentation/features/sessions/SentAttachments";
import { SharedFolderNotice } from "@/presentation/features/sessions/SharedFolderNotice";
import { useMessageDraft } from "@/presentation/features/sessions/useMessageDraft";
import { useCliName } from "@/presentation/hooks/useCliName";

type ConversationProps = {
  projectId: string;
  sessionId: string;
};

/** What was said and done in a conversation, and the place to go on with it. */
export function Conversation({ projectId, sessionId }: ConversationProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const sessionQuery = useAgentSession(projectId, sessionId);
  const session = sessionQuery.data;
  const runs = useAgentSessionRuns(projectId, sessionId);
  const liveId = session?.run?.id ?? null;
  const followed = useFollowedRun(projectId, liveId);
  const send = useSendAgentSessionMessage(projectId, sessionId);
  const sumUp = useSumUpAgentSession(projectId, sessionId);
  const writeHandOff = useWriteHandOff(projectId, sessionId);
  const learn = useLearnFromConversation(projectId, sessionId);
  const proposals = useMemoryProposals(projectId).data;
  // Told later, they come back with the next thing that the agent learns.
  const [laterCount, setLaterCount] = useState(0);
  const [merging, setMerging] = useState(false);
  const [handingOff, setHandingOff] = useState(false);
  const queue = useChangeMessageQueue(projectId, sessionId);
  const answerRequest = useAnswerAgentRequest(projectId);
  const showSide = useShowInSidePanel("conversation");
  const scroller = useRef<HTMLDivElement>(null);
  const draft = useMessageDraft();
  const [picked, setPicked] = useState<SessionAgent | null>(null);
  const [openPath, setOpenPath] = useState<string | null>(null);
  const [rawOf, setRawOf] = useState<string | null>(null);

  const permission = picked?.permission ?? session?.permission;
  const other = useAgentInProject(
    projectId,
    sessionId,
    session?.copyBranch === null && permission !== "read_only",
  );

  const turns = useMemo(() => sessionTurns(session?.messages ?? []), [session?.messages]);
  // It stays on screen as it was when it ends.
  const followedId = liveId ?? followed?.run.id ?? null;
  const lastId = turns.at(-1)?.runId ?? null;
  const isKept = (runId: string | null) => runs.data?.some((own) => own.run.id === runId) ?? false;
  const lastEnded = useRunOutput(
    projectId,
    lastId !== followedId && isKept(lastId) ? lastId : null,
  );
  const rawEnded = useRunOutput(projectId, rawOf !== followedId ? rawOf : null);
  const live = followed?.run.id === followedId ? followed : null;
  const last = lastId === followedId ? live : (lastEnded.data ?? null);
  const copy = useSessionCopyChanges(session ?? null).data;
  // A copy tells everything that the conversation did, and not only its last answer.
  const files = useMemo(
    () => (copy ? copy.files.map(asChangedFile) : changedFiles(last?.items ?? [])),
    [copy, last?.items],
  );
  const usage = useMemo(() => {
    const ended = (runs.data ?? []).filter((own) => own.run.id !== live?.run.id);
    return sumUsage([...ended.map((own) => own.usage), ...(live ? [live.usage] : [])]);
  }, [live, runs.data]);

  const provider = picked?.providerSlug ?? session?.providerSlug;
  // What was undone is not in the memory of the agent, and neither is the work of another CLI.
  const readings = useMemo(() => {
    const said = new Set(turns.map((turn) => turn.runId));
    const ended = (runs.data ?? []).filter((own) => own.run.id !== live?.run.id);
    return [...ended, ...(live ? [live] : [])]
      .filter((own) => own.run.providerSlug === provider && said.has(own.run.id))
      .sort((left, right) => left.run.startedAtUnixMs - right.run.startedAtUnixMs)
      .map(({ run, model, context }): ContextReading => ({ runId: run.id, model, context }));
  }, [live, provider, runs.data, turns]);

  // A conversation opens at its end, and goes there with each message.
  // biome-ignore lint/correctness/useExhaustiveDependencies: a new turn moves the end
  useEffect(() => {
    if (scroller.current) {
      scroller.current.scrollTop = scroller.current.scrollHeight;
    }
  }, [turns.length, runs.isSuccess]);

  if (!session) {
    return (
      <div className="space-y-2 p-4 text-sm">
        <p>{t(sessionQuery.isLoading ? "state.loading" : "sessions.notFound")}</p>
        {sessionQuery.isError ? (
          <Link to="/sessions" className="text-primary underline-offset-4 hover:underline">
            {t("sessions.new")}
          </Link>
        ) : null}
      </div>
    );
  }

  if (merging && session.copyBranch) {
    const back = () => setMerging(false);
    return <CopyMergeView session={session} branch={session.copyBranch} onBack={back} />;
  }

  const working = liveId !== null;
  const waits = live?.items.some(waitsForPerson) ?? session.run?.waitsForPerson ?? false;
  const agent = picked ?? {
    providerSlug: session.providerSlug,
    permission: session.permission,
  };
  const goOn: GoOn = {
    projectId,
    busy: working || send.isPending,
    with: (providerSlug) =>
      send.mutate({
        message: { content: t("sessions.goOnMessage"), attachments: [] },
        agent: { ...agent, providerSlug },
      }),
  };
  const state = waits ? "waiting" : sessionState(session);
  const clear = () => {
    draft.clear();
    setPicked(null);
  };
  // While the agent works a message waits for it, with the choices of now.
  const say = () => {
    const message = draft.message();
    if (working) {
      queue.mutate({ type: "add", message: { ...message, ...agent } }, { onSuccess: clear });
    } else {
      send.mutate({ message, agent }, { onSuccess: clear });
    }
  };
  const summary = handOffSummary(turns);
  const handOff = () => {
    setHandingOff(true);
    if (summary === null) {
      writeHandOff.mutate();
    }
  };
  const now = currentContext(readings);
  const context: ConversationContext | null = now && {
    now,
    runs: readings,
    turns,
    cliName: cliName(agent.providerSlug),
    sumUp:
      session.canSumUp && agent.providerSlug === session.providerSlug ? () => sumUp.mutate() : null,
    handOff,
    ready: !working && !send.isPending && !sumUp.isPending,
  };
  const learned = proposals?.filter((own) => own.origin.ownerId === sessionId) ?? [];
  const reviews = learned.length > laterCount && !working;
  const raw = rawOf === followedId ? live?.raw : rawEnded.data?.raw;

  return (
    <>
      <section
        className="flex min-w-0 flex-1 flex-col overflow-y-auto bg-surface-canvas"
        data-testid="sessions-conversation"
      >
        <ConversationHeader
          projectId={projectId}
          session={session}
          output={live}
          onHandOff={handOff}
        />
        {session.copyBranch ? (
          <ConversationCopy
            session={session}
            branch={session.copyBranch}
            onSeeChanges={() => showSide("changes")}
            onMerge={() => setMerging(true)}
          />
        ) : null}
        <div
          ref={scroller}
          className="min-h-0 flex-1 overflow-y-auto px-[22px] py-5"
          data-run-scroll
        >
          <div className="mx-auto flex max-w-[860px] flex-col gap-3">
            {turns.map((turn) => (
              <div key={turn.id} className="flex flex-col gap-3" data-testid="sessions-turn">
                <SentAttachments
                  projectId={projectId}
                  sessionId={sessionId}
                  attachments={turn.attachments}
                />
                {turn.question ? (
                  <p className="max-w-[80%] self-end rounded-2xl rounded-br-sm border border-border-subtle bg-surface-interactive px-3.5 py-2.5 text-sm leading-[21px] break-words whitespace-pre-wrap">
                    {turn.question}
                  </p>
                ) : null}
                {turn.recalled.length > 0 ? (
                  <RecalledKnowledge
                    pieces={turn.recalled}
                    last={turn === turns.findLast((own) => !own.learns && !own.merges)}
                  />
                ) : null}
                {turn.handsOff ? (
                  <p className="flex items-center gap-2 px-2.5 text-[13px] text-text-secondary">
                    <MessageSquareShare className="size-3.5 shrink-0" aria-hidden />
                    {t("sessions.handOff.mark")}
                  </p>
                ) : null}
                {turn.learns ? (
                  <p className="flex items-center gap-2 px-2.5 text-[13px] text-text-secondary">
                    <Brain className="size-3.5 shrink-0" aria-hidden />
                    {t("sessions.learned.mark")}
                  </p>
                ) : null}
                {turn.merges ? (
                  <p className="flex items-center gap-2 px-2.5 text-[13px] text-text-secondary">
                    <GitMerge className="size-3.5 shrink-0" aria-hidden />
                    {t("sessions.merge.mark")}
                  </p>
                ) : null}
                {turn.runId !== null && turn.runId === followedId ? (
                  <RunTimeline
                    output={live}
                    loading
                    place="conversation"
                    cliName={cliName(session.run?.providerSlug ?? live?.run.providerSlug ?? "")}
                    onShowRaw={() => setRawOf(turn.runId)}
                    answer={{
                      busy: answerRequest.isPending,
                      send: (itemId, answer) =>
                        answerRequest.mutate({ runId: turn.runId as string, itemId, answer }),
                    }}
                    goOn={turn.runId === lastId ? goOn : undefined}
                  />
                ) : (
                  <EndedTurn
                    projectId={projectId}
                    turn={turn}
                    run={runs.data?.find((own) => own.run.id === turn.runId) ?? null}
                    loading={runs.isLoading}
                    onShowRaw={() => setRawOf(turn.runId)}
                    goOn={turn.runId === lastId ? goOn : undefined}
                  />
                )}
              </div>
            ))}
          </div>
        </div>
        <div className="flex min-h-0 flex-col px-[22px] pb-4">
          <div className="mx-auto flex min-h-0 w-full max-w-[860px] flex-col gap-2">
            {other && !working ? <SharedFolderNotice agent={other} /> : null}
            {reviews ? (
              <LearnedNotice
                projectId={projectId}
                proposals={learned}
                context={context}
                onLater={() => setLaterCount(learned.length)}
              />
            ) : context ? (
              <ContextNotice context={context} />
            ) : null}
            <MessageQueue projectId={projectId} session={session} state={state} />
            <ConversationComposer
              projectId={projectId}
              sessionId={sessionId}
              draft={draft}
              agent={agent}
              onAgentChange={setPicked}
              placeholder={t(
                waits
                  ? "sessions.answerAbove"
                  : working
                    ? "sessions.writeMeanwhile"
                    : "sessions.nextMessage",
              )}
              sendLabel={t(working ? "sessions.queue.add" : "sessions.send")}
              meter={context ? <ContextMeter context={context} /> : null}
              ready={working ? !queue.isPending : !send.isPending && !sumUp.isPending}
              onSend={say}
            />
          </div>
        </div>
      </section>
      <SidePanel
        screen="conversation"
        tabs={[
          {
            id: "details",
            icon: Info,
            label: t("sidePanel.details"),
            content: () => (
              <ConversationInspector
                projectId={projectId}
                session={session}
                model={last?.model ?? null}
                usage={usage}
                context={context}
                items={last?.items ?? []}
                memory={
                  <MemoryPane
                    recalled={turns.reduce((sum, turn) => sum + turn.recalled.length, 0)}
                    waiting={learned.length}
                    ready={turns.length > 0 && !working && !send.isPending && !learn.isPending}
                    onLearn={() => learn.mutate()}
                    onReview={() => setLaterCount(0)}
                  />
                }
              />
            ),
          },
          {
            id: "changes",
            icon: FileDiff,
            label: t("cardJourney.pane.changes"),
            count: files.length,
            content: () => <ChangesTab files={files} openPath={openPath} onOpen={setOpenPath} />,
          },
          {
            id: "files",
            icon: FolderTree,
            label: t("sidePanel.files"),
            text: t("sidePanel.filesText"),
            content: () => <FilesTab projectId={projectId} />,
          },
          {
            id: "subagents",
            icon: Bot,
            label: t("sidePanel.subagents"),
            text: t("sidePanel.subagentsText"),
            content: () => <SubagentsTab items={last?.items ?? []} />,
          },
          {
            id: "notes",
            icon: NotebookPen,
            label: t("sidePanel.notes"),
            text: t("sidePanel.notesText"),
            content: () => <ConversationNotes sessionId={session.id} />,
          },
        ]}
      />
      {handingOff ? (
        <HandOffDialog
          projectId={projectId}
          session={session}
          summary={working ? null : summary}
          writing={working || writeHandOff.isPending}
          onWrite={() => writeHandOff.mutate()}
          onClose={() => setHandingOff(false)}
        />
      ) : null}
      <Dialog open={rawOf !== null} onOpenChange={() => setRawOf(null)}>
        <DialogContent
          aria-describedby={undefined}
          className="max-h-[85vh] overflow-y-auto sm:max-w-3xl"
        >
          <DialogHeader>
            <DialogTitle>{t("sessions.rawTitle")}</DialogTitle>
          </DialogHeader>
          <pre className="font-mono text-xs leading-[19px] break-all whitespace-pre-wrap text-text-secondary">
            {raw || t("sessions.rawEmpty")}
          </pre>
        </DialogContent>
      </Dialog>
    </>
  );
}
