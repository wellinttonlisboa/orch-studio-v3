import { Link } from "@tanstack/react-router";
import { Clock3 } from "lucide-react";
import { useTranslation } from "react-i18next";
import {
  type AgentSession,
  type AgentSessionState,
  sessionState,
} from "@/domain/agentSession/agentSession";
import { Spinner } from "@/presentation/components/ui/spinner";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

type ConversationListItemProps = {
  session: AgentSession;
  now: number;
  /** Whether the time of the last message says something. */
  timed: boolean;
  current: boolean;
  cliName: string;
};

export function ConversationListItem({
  session,
  now,
  timed,
  current,
  cliName,
}: ConversationListItemProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const state = sessionState(session);
  const time = formats.time(session.updatedAtUnixMs);
  const stands = {
    waiting: t("sessions.state.waiting"),
    working: t("sessions.state.working", {
      time: formats.duration(now - (session.run?.startedAtUnixMs ?? now)),
    }),
    failed: timed ? t("sessions.state.failedAt", { time }) : t("sessions.state.failed"),
    stopped: timed ? t("sessions.state.stoppedAt", { time }) : t("sessions.state.stopped"),
    idle: timed ? time : null,
  }[state];
  const count = session.queue.length;
  const queued = count > 0 ? t("sessions.queue.count", { count }) : null;
  return (
    <Link
      to="/sessions/$sessionId"
      params={{ sessionId: session.id }}
      aria-current={current ? "page" : undefined}
      data-state={state}
      className={cn(
        "grid grid-cols-[14px_minmax(0,1fr)] gap-x-2.5 rounded-lg border border-transparent px-2 py-1.5 hover:bg-surface-interactive/60",
        current && "border-border-subtle bg-surface-interactive",
      )}
    >
      <span className="grid h-5 place-items-center">
        <StateMark state={state} />
      </span>
      <span className="truncate text-[13.5px] leading-5 font-medium">{session.title}</span>
      <span className="col-start-2 truncate text-xs text-text-secondary tabular-nums">
        {[stands, queued, cliName].filter(Boolean).join(" · ")}
      </span>
    </Link>
  );
}

function StateMark({ state }: { state: AgentSessionState }) {
  if (state === "waiting") {
    return <Clock3 className="size-3.5 text-status-amber" aria-hidden />;
  }
  if (state === "working") {
    return <Spinner />;
  }
  return (
    <span
      aria-hidden
      className={cn("size-2 rounded-full bg-text-muted/60", state === "failed" && "bg-status-rose")}
    />
  );
}
