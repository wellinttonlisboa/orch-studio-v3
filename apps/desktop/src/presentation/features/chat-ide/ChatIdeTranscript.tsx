import { useVirtualizer } from "@tanstack/react-virtual";
import { Bot } from "lucide-react";
import { useEffect, useLayoutEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { AgentItem, AgentRequestAnswer } from "@/domain/agentRun/agentRun";
import { planSteps } from "@/domain/agentRun/agentRunTimeline";
import type { TaskPrompt } from "@/domain/board/taskPrompt";
import { chatRows, planChecklist } from "@/domain/chatIde/chatTranscript";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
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
  streamDetail: string;
  worktree: string;
  answering: boolean;
  focusApproval: boolean;
  onAnswer: (itemId: string, answer: AgentRequestAnswer) => void;
};

function estimateRow(type: string): number {
  if (type === "edit") {
    return 260;
  }
  if (type === "bash") {
    return 150;
  }
  if (type === "plan") {
    return 130;
  }
  if (type === "approval") {
    return 72;
  }
  if (type === "message") {
    return 80;
  }
  return 40;
}

/** Virtualized agent transcript. */
export function ChatIdeTranscript({
  items,
  tasks,
  running,
  agent,
  streamDetail,
  worktree,
  answering,
  focusApproval,
  onAnswer,
}: ChatIdeTranscriptProps) {
  const { t } = useTranslation();
  const parent = useRef<HTMLDivElement>(null);
  const steps = planSteps(items);
  const checklist = planChecklist(tasks, steps);
  const rows = chatRows(items, checklist.length > 0);
  const lastEdit = [...rows].reverse().find((row) => row.type === "edit")?.id;
  const rowKey = rows.map((row) => row.id).join("|");
  const virtual = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parent.current,
    estimateSize: (index) => estimateRow(rows[index]?.type ?? "other"),
    overscan: 12,
  });

  useLayoutEffect(() => {
    const root = parent.current;
    if (!root) {
      return;
    }
    const sync = () => {
      if (rowKey.length === 0) {
        return;
      }
      for (const node of root.querySelectorAll<HTMLElement>("[data-index]")) {
        const index = Number(node.dataset.index);
        if (Number.isInteger(index)) {
          virtual.resizeItem(index, node.offsetHeight);
        }
      }
    };
    sync();
    if (typeof ResizeObserver === "undefined") {
      return;
    }
    const observer = new ResizeObserver(sync);
    for (const node of root.querySelectorAll("[data-index]")) {
      observer.observe(node);
    }
    return () => observer.disconnect();
  }, [rowKey, virtual]);

  useEffect(() => {
    if (!focusApproval) {
      return;
    }
    const node = parent.current?.querySelector<HTMLElement>("[data-testid='chat-ide-approval']");
    if (!node) {
      return;
    }
    node.scrollIntoView({ block: "center" });
    node.focus();
  }, [focusApproval]);

  return (
    <div
      ref={parent}
      className="min-h-0 flex-1 overflow-auto px-3.5 py-2"
      data-testid="chat-ide-transcript"
    >
      {rows.length === 0 ? (
        <ShellEmptyState
          testId="chat-ide-empty"
          icon={Bot}
          title={t("chatIde.emptyTitle")}
          description={t("chatIde.empty")}
        />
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
                className="absolute top-0 left-0 w-full pb-2"
                style={{ transform: `translateY(${row.start}px)` }}
                ref={virtual.measureElement}
                data-index={row.index}
              >
                {own.type === "thought" ? (
                  <ChatThinkingRow item={own.item} steps={own.steps} />
                ) : null}
                {own.type === "read" ? <ChatToolCard kind="read" items={own.items} /> : null}
                {own.type === "edit" ? (
                  <ChatToolCard kind="edit" item={own.item} defaultOpen={own.id === lastEdit} />
                ) : null}
                {own.type === "bash" ? (
                  <ChatToolCard kind="bash" item={own.item} defaultOpen />
                ) : null}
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
      {running ? (
        <div className="pt-2">
          <ChatStreamingRow agent={agent} detail={streamDetail} />
        </div>
      ) : null}
    </div>
  );
}
