import { ListOrdered, Play } from "lucide-react";
import { type DragEvent, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useChangeMessageQueue } from "@/application/useCases/agentSession/useChangeMessageQueue";
import type { AgentSession, AgentSessionState } from "@/domain/agentSession/agentSession";
import { movedTo } from "@/domain/agentSession/queuedMessage";
import { Button } from "@/presentation/components/ui/button";
import { QueuedMessageRow } from "@/presentation/features/sessions/QueuedMessageRow";

/** Between one answer and the next message nobody works for a moment. */
const MOMENT_MS = 3_000;

type MessageQueueProps = {
  projectId: string;
  session: AgentSession;
  state: AgentSessionState;
};

/** Messages that go one by one, each when the agent ends the one before. */
export function MessageQueue({ projectId, session, state }: MessageQueueProps) {
  const { t } = useTranslation();
  const change = useChangeMessageQueue(projectId, session.id);
  const [dragged, setDragged] = useState<string | null>(null);
  const late = useLate(state === "idle");
  const { queue } = session;
  const ids = queue.map((own) => own.id);
  const [next] = queue;
  if (!next) {
    return null;
  }
  const parked = state === "failed" || state === "stopped" || (state === "idle" && late);
  const stands = state === "idle" && !parked ? "working" : state;
  const move = (id: string, place: number) => {
    if (ids.indexOf(id) !== place) {
      change.mutate({ type: "reorder", ids: movedTo(ids, id, place) });
    }
  };
  const drop = (event: DragEvent, place: number) => {
    event.preventDefault();
    if (dragged) {
      move(dragged, place);
    }
    setDragged(null);
  };
  return (
    <section
      aria-label={t("sessions.queue.label")}
      className="flex min-h-9 flex-col overflow-hidden rounded-xl border border-border-hairline bg-surface-docked"
      data-testid="message-queue"
    >
      <header className="flex min-h-9 shrink-0 items-center gap-2 border-b border-border-hairline px-3 py-1">
        <ListOrdered className="size-3.5 shrink-0 text-accent-brand-bright" aria-hidden />
        <p className="min-w-0 flex-1 text-[12.5px] text-text-secondary" role="status">
          <span className="mr-2 font-semibold text-text-primary">
            {t(
              parked
                ? "sessions.queue.parked"
                : stands === "waiting"
                  ? "sessions.queue.forYou"
                  : "sessions.queue.title",
            )}
          </span>
          {t(`sessions.queue.text.${stands}`)}
        </p>
        {parked ? (
          <Button
            size="xs"
            variant="outline"
            disabled={change.isPending}
            onClick={() => change.mutate({ type: "send", id: next.id })}
          >
            <Play aria-hidden />
            {t("sessions.queue.goOn")}
          </Button>
        ) : null}
      </header>
      <ol className="max-h-60 min-h-0 overflow-y-auto">
        {queue.map((message, place) => (
          <QueuedMessageRow
            key={message.id}
            message={message}
            place={place}
            dragged={dragged === message.id}
            busy={change.isPending}
            onDrag={setDragged}
            onDrop={(event) => drop(event, place)}
            onMove={(to) => move(message.id, Math.min(queue.length - 1, Math.max(0, to)))}
            onChange={change.mutate}
          />
        ))}
      </ol>
    </section>
  );
}

/** Whether something is so for a while already. */
function useLate(so: boolean): boolean {
  const [late, setLate] = useState(false);
  useEffect(() => {
    setLate(false);
    if (!so) {
      return;
    }
    const timer = setTimeout(() => setLate(true), MOMENT_MS);
    return () => clearTimeout(timer);
  }, [so]);
  return late;
}
