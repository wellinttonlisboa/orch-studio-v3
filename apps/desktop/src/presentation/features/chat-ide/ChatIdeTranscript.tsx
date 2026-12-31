import { useVirtualizer } from "@tanstack/react-virtual";
import { useRef } from "react";
import { useTranslation } from "react-i18next";
import type { AgentItem, AgentRequestAnswer } from "@/domain/agentRun/agentRun";
import { planSteps } from "@/domain/agentRun/agentRunTimeline";
import type { TaskPrompt } from "@/domain/board/taskPrompt";
import { chatRows, planChecklist } from "@/domain/chatIde/chatTranscript";
import { ChatApprovalCard } from "@/presentation/features/chat-ide/ChatApprovalCard";
import { ChatExecutionPlan } from "@/presentation/features/chat-ide/ChatExecutionPlan";
import { ChatMarkdown } from "@/presentation/features/chat-ide/ChatMarkdown";
import { ChatStreamingRow } from "@/presentation/features/chat-ide/ChatStreamingRow";
import { ChatThinkingRow } from "@/presentation/features/chat-ide/ChatThinkingRow";
import { ChatToolCard } from "@/presentation/features/chat-ide/ChatToolCard";

type ChatIdeTranscriptProps = {
  items: AgentItem[];
  tasks: TaskPrompt[];
  running: boolean;
  agent: string;
  worktree: string;
  answering: boolean;
  onAnswer: (itemId: string, answer: AgentRequestAnswer) => void;
};

/** Virtualized agent transcript. */
export function ChatIdeTranscript({
  items,
  tasks,
  running,
  agent,
  worktree,
  answering,
  onAnswer,
}: ChatIdeTranscriptProps) {
  const { t } = useTranslation();
  const parent = useRef<HTMLDivElement>(null);
  const steps = planSteps(items);
  const checklist = planChecklist(tasks, steps);
  const rows = chatRows(items, checklist.length > 0);
  const lastMessage = [...items].reverse().find((item) => item.kind.type === "message");
  const detail =
    lastMessage?.kind.type === "message"
      ? (lastMessage.kind.text.trim().split("\n").at(-1) ?? "")
      : "";
  const virtual = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parent.current,
    estimateSize: () => 48,
    overscan: 8,
  });

  return (
    <div
      ref={parent}
      className="min-h-0 flex-1 overflow-auto px-3.5 py-2"
      data-testid="chat-ide-transcript"
    >
      {rows.length === 0 ? (
        <p className="text-[12px] text-text-muted">{t("chatIde.empty")}</p>
      ) : (
        <div className="relative w-full" style={{ height: virtual.getTotalSize() }}>
          {virtual.getVirtualItems().map((row) => {
            const own = rows[row.index];
            if (!own) {
              return null;
            }
            return (
              <div
                key={own.id}
                className="absolute top-0 left-0 w-full pb-1.5"
                style={{ transform: `translateY(${row.start}px)` }}
                ref={virtual.measureElement}
                data-index={row.index}
              >
                {own.type === "thought" ? (
                  <ChatThinkingRow item={own.item} steps={own.steps} />
                ) : null}
                {own.type === "read" ? <ChatToolCard kind="read" items={own.items} /> : null}
                {own.type === "edit" ? <ChatToolCard kind="edit" item={own.item} /> : null}
                {own.type === "bash" ? <ChatToolCard kind="bash" item={own.item} /> : null}
                {own.type === "plan" ? <ChatExecutionPlan items={checklist} /> : null}
                {own.type === "approval" ? (
                  <ChatApprovalCard
                    item={own.item}
                    worktree={worktree}
                    busy={answering}
                    onAnswer={(answer) => onAnswer(own.item.id, answer)}
                  />
                ) : null}
                {own.type === "message" && own.item.kind.type === "message" ? (
                  <ChatMarkdown
                    text={own.item.kind.text}
                    streaming={running && own.item.state === "in_progress"}
                  />
                ) : null}
                {own.type === "other" ? (
                  <p className="text-[12px] text-text-muted">
                    {own.item.kind.type === "error" ? own.item.kind.message : own.item.output}
                  </p>
                ) : null}
              </div>
            );
          })}
        </div>
      )}
      {running ? <ChatStreamingRow agent={agent} detail={detail} /> : null}
    </div>
  );
}
