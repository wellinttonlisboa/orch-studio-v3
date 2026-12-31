import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAnswerAgentRequest } from "@/application/useCases/agentRun/useAnswerAgentRequest";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { useCardRunView } from "@/application/useCases/cardOrchestration/useCardRunView";
import { useCardTaskPrompts } from "@/application/useCases/cardOrchestration/useCardTaskPrompts";
import { useStartCardRun } from "@/application/useCases/cardOrchestration/useStartCardRun";
import { useStopCardRun } from "@/application/useCases/cardOrchestration/useStopCardRun";
import { useCardFollowUps } from "@/application/useCases/chatIde/useCardFollowUps";
import { useQueueCardFollowUp } from "@/application/useCases/chatIde/useQueueCardFollowUp";
import { useRemoveCardFollowUp } from "@/application/useCases/chatIde/useRemoveCardFollowUp";
import { useRewriteCardFollowUp } from "@/application/useCases/chatIde/useRewriteCardFollowUp";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { PROVIDER_DEFAULT_MODEL_ID } from "@/domain/agentProfile/providerModelCatalog";
import { waitsForPerson } from "@/domain/agentRun/agentRun";
import { shortCliName } from "@/domain/ide/shortCliName";
import { ChatComposer } from "@/presentation/features/chat-ide/ChatComposer";
import { ChatFollowUpQueue } from "@/presentation/features/chat-ide/ChatFollowUpQueue";
import { ChatIdeHeader } from "@/presentation/features/chat-ide/ChatIdeHeader";
import { ChatIdeTerminalPane } from "@/presentation/features/chat-ide/ChatIdeTerminalPane";
import { ChatIdeTranscript } from "@/presentation/features/chat-ide/ChatIdeTranscript";
import { useCliName } from "@/presentation/hooks/useCliName";

type ChatIdeFeatureProps = {
  projectId: string;
  cardId: string;
  focusApproval?: boolean;
};

/** Agent tab of a card: IDE-style transcript and composer. */
export function ChatIdeFeature({ projectId, cardId, focusApproval = false }: ChatIdeFeatureProps) {
  const { t } = useTranslation();
  const journey = useCardJourney(projectId, cardId).data;
  const view = useCardRunView(projectId, cardId);
  const tasks = useCardTaskPrompts(projectId, cardId).data ?? [];
  const status = useCardGitStatus(projectId, cardId).data;
  const followUps = useCardFollowUps(projectId, cardId).data ?? [];
  const queue = useQueueCardFollowUp(projectId, cardId);
  const rewrite = useRewriteCardFollowUp(projectId, cardId);
  const remove = useRemoveCardFollowUp(projectId, cardId);
  const start = useStartCardRun(projectId, cardId);
  const stop = useStopCardRun(projectId, cardId);
  const answer = useAnswerAgentRequest(projectId, cardId);
  const cliName = useCliName();
  const modeKey = `code-studio-chat-ide-mode:${cardId}`;
  const [mode, setModeState] = useState<"chat" | "terminal">(() =>
    sessionStorage.getItem(modeKey) === "terminal" ? "terminal" : "chat",
  );
  const setMode = (next: "chat" | "terminal") => {
    sessionStorage.setItem(modeKey, next);
    setModeState(next);
  };
  const detected = useDetectedAgents().data?.agents ?? [];
  const [provider, setProvider] = useState(view.output?.run.providerSlug ?? "claude_code");
  const [modelId, setModelId] = useState(PROVIDER_DEFAULT_MODEL_ID);
  const [effort, setEffort] = useState("high");
  const card = journey?.card;
  const human = card?.humanId ?? status?.humanId ?? cardId;
  const title = t("chatIde.title", { id: human, title: card?.title ?? "" });
  const stage = card ? t(`cardStage.${card.stage}`) : t("cardStage.implement");
  const running = view.running;
  const items = view.output?.items ?? [];
  const waiting = items.some(waitsForPerson);
  const slug = view.output?.run.providerSlug ?? provider;
  const agent = shortCliName(slug, cliName(slug));
  const lastMessage = [...items].reverse().find((item) => item.kind.type === "message");
  const streamDetail =
    lastMessage?.kind.type === "message"
      ? (lastMessage.kind.text.trim().split("\n").at(-1) ?? "")
      : "";

  useEffect(() => {
    setModeState(sessionStorage.getItem(modeKey) === "terminal" ? "terminal" : "chat");
  }, [modeKey]);

  useEffect(() => {
    if (view.output?.run.providerSlug) {
      setProvider(view.output.run.providerSlug);
    }
  }, [view.output?.run.providerSlug]);

  useEffect(() => {
    if (view.output?.run.providerSlug || detected.length === 0) {
      return;
    }
    if (!detected.some((agent) => agent.kind === provider)) {
      const installed = detected.find((agent) => agent.installed) ?? detected[0];
      if (installed) {
        setProvider(installed.kind);
      }
    }
  }, [detected, provider, view.output?.run.providerSlug]);

  useEffect(() => {
    if (view.output?.model) {
      setModelId(view.output.model);
    }
  }, [view.output?.model]);

  const send = (text: string) => {
    const choice = {
      prompt: text,
      providerSlug: provider,
      modelId: modelId === PROVIDER_DEFAULT_MODEL_ID ? null : modelId,
      reasoningEffort: effort,
      permissionCeiling: "approval_required",
    };
    if (running) {
      queue.mutate({
        content: text,
        providerSlug: provider,
        modelId: choice.modelId,
        reasoningEffort: effort,
      });
      return;
    }
    start.mutate(choice);
  };

  return (
    <div
      className="flex h-full min-h-0 flex-1 flex-col bg-surface-elevated"
      data-testid="chat-ide"
      data-workbench=""
    >
      <ChatIdeHeader
        title={title}
        stage={stage}
        context={view.output?.context ?? null}
        running={running}
        stopping={stop.isPending}
        mode={mode}
        onStop={() => stop.mutate()}
        onMode={setMode}
      />
      {mode === "terminal" ? (
        <ChatIdeTerminalPane projectId={projectId} cardId={cardId} onChat={() => setMode("chat")} />
      ) : (
        <>
          <ChatIdeTranscript
            items={items}
            tasks={tasks}
            running={running}
            agent={agent}
            streamDetail={streamDetail}
            worktree={human}
            answering={answer.isPending}
            focusApproval={focusApproval}
            onAnswer={(itemId, own) => {
              const runId = view.output?.run.id;
              if (runId) {
                answer.mutate({ runId, itemId, answer: own });
              }
            }}
          />
          <div className="px-3.5">
            <ChatFollowUpQueue
              items={followUps}
              onRewrite={(id, content) => rewrite.mutate({ id, content })}
              onRemove={(id) => remove.mutate(id)}
            />
          </div>
          <ChatComposer
            projectId={projectId}
            cardId={cardId}
            running={running}
            waiting={waiting}
            context={view.output?.context ?? null}
            provider={provider}
            modelId={modelId}
            effort={effort}
            onProvider={setProvider}
            onModel={setModelId}
            onEffort={setEffort}
            onSend={send}
          />
        </>
      )}
    </div>
  );
}
