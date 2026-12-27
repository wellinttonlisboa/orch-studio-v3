import { Plus } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  useCreateSessionCheckpoint,
  useSessionCheckpoints,
} from "@/application/useCases/sessionDurable/useSessionCheckpoints";
import { type AgentSession, titleOfMessage } from "@/domain/agentSession/agentSession";
import type { SessionCheckpoint } from "@/domain/sessionDurable/sessionDurable";
import { Button } from "@/presentation/components/ui/button";
import { Pane } from "@/presentation/components/ui/pane";
import { SessionRewindDialog } from "@/presentation/features/sessions/SessionRewindDialog";
import { useFormats } from "@/presentation/hooks/useFormats";

type ConversationCheckpointsProps = {
  projectId: string;
  session: AgentSession;
};

/** Points of the conversation, and of the files, to go back to. */
export function ConversationCheckpoints({ projectId, session }: ConversationCheckpointsProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const checkpoints = useSessionCheckpoints(session.id).data ?? [];
  const create = useCreateSessionCheckpoint(session.id);
  const [target, setTarget] = useState<SessionCheckpoint | null>(null);
  // The files change under a working agent.
  const working = session.run !== null;
  const lastQuestion = session.messages.findLast((message) => message.role === "user")?.content;
  return (
    <Pane title={t("sessions.checkpoints")} aside={checkpoints.length || null}>
      {checkpoints.length > 0 ? (
        <ul className="mb-2 space-y-0.5 text-[13px]" data-testid="sessions-checkpoints">
          {checkpoints
            .toSorted((left, right) => right.createdAtUnixMs - left.createdAtUnixMs)
            .map((checkpoint) => (
              <li key={checkpoint.id} className="flex items-center gap-2">
                <span className="min-w-0 flex-1">
                  <span className="block truncate" title={checkpoint.label}>
                    {checkpoint.label || t("sessions.checkpointUnnamed")}
                  </span>
                  <span className="block text-xs text-text-secondary">
                    {formats.dateTime(checkpoint.createdAtUnixMs)}
                  </span>
                </span>
                <Button
                  size="xs"
                  variant="ghost"
                  disabled={working}
                  onClick={() => setTarget(checkpoint)}
                >
                  {t("sessions.rewind.action")}
                </Button>
              </li>
            ))}
        </ul>
      ) : null}
      <p className="mb-2 text-[13px] text-text-secondary">
        {t(working ? "sessions.checkpointsWorking" : "sessions.checkpointsText")}
      </p>
      <Button
        size="xs"
        variant="outline"
        disabled={working || create.isPending}
        data-testid="sessions-checkpoint-create"
        onClick={() =>
          create.mutate(
            lastQuestion
              ? t("sessions.checkpointAfter", { message: titleOfMessage(lastQuestion) })
              : undefined,
          )
        }
      >
        <Plus aria-hidden />
        {t("sessions.checkpointCreate")}
      </Button>
      {target ? (
        <SessionRewindDialog
          projectId={projectId}
          sessionId={session.id}
          checkpoint={target}
          onClose={() => setTarget(null)}
        />
      ) : null}
    </Pane>
  );
}
