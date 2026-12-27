import { useNavigate } from "@tanstack/react-router";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";
import { useContinueElsewhere } from "@/application/useCases/agentSession/useContinueElsewhere";
import { useStopAgentSession } from "@/application/useCases/agentSession/useStopAgentSession";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Label } from "@/presentation/components/ui/label";
import { Spinner } from "@/presentation/components/ui/spinner";
import { Textarea } from "@/presentation/components/ui/textarea";
import { AgentPicker } from "@/presentation/features/sessions/AgentPicker";
import { useCliName } from "@/presentation/hooks/useCliName";

const SUMMARY_ID = "hand-off-summary";

type HandOffDialogProps = {
  projectId: string;
  session: AgentSession;
  /** What the agent wrote, when it ended. */
  summary: string | null;
  /** Whether the agent is writing it. */
  writing: boolean;
  onWrite: () => void;
  onClose: () => void;
};

/** The person reads, and may change, everything that the new conversation will know. */
export function HandOffDialog({
  projectId,
  session,
  summary,
  writing,
  onWrite,
  onClose,
}: HandOffDialogProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const cliName = useCliName();
  const go = useContinueElsewhere(projectId, session.id);
  const stop = useStopAgentSession(projectId, session.id);
  const [typed, setTyped] = useState<string | null>(null);
  const [agent, setAgent] = useState<SessionAgent>({
    providerSlug: session.providerSlug,
    permission: session.permission,
  });
  const [picking, setPicking] = useState(false);
  const text = typed ?? summary ?? "";
  const cli = cliName(session.providerSlug);
  const begin = () => {
    const prefix = t("sessions.handOff.title", { title: "" });
    const title = session.title.startsWith(prefix)
      ? session.title
      : t("sessions.handOff.title", { title: session.title });
    const content = t("sessions.handOff.message", { summary: text.trim() });
    go.mutate(
      { title, content, agent },
      {
        onSuccess: ({ id }) => {
          onClose();
          void navigate({ to: "/sessions/$sessionId", params: { sessionId: id } });
        },
      },
    );
  };
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())}>
      <DialogContent className="sm:max-w-2xl" data-testid="hand-off">
        <DialogHeader>
          <DialogTitle>{t("sessions.handOff.action")}</DialogTitle>
          <DialogDescription>
            {t(session.copyBranch ? "sessions.handOff.textWithCopy" : "sessions.handOff.text")}
          </DialogDescription>
        </DialogHeader>
        <div className="min-w-0 space-y-2">
          <Label htmlFor={SUMMARY_ID}>{t("sessions.handOff.summary")}</Label>
          {writing ? (
            <div
              className="flex min-h-40 items-center justify-center gap-2.5 rounded-md border border-border-subtle text-[13px] text-text-secondary"
              role="status"
            >
              <Spinner />
              {t("sessions.handOff.writing", { cli })}
              <Button
                size="xs"
                variant="ghost"
                disabled={stop.isPending || session.run === null}
                onClick={() => stop.mutate()}
              >
                {t("sessions.stop")}
              </Button>
            </div>
          ) : (
            <Textarea
              id={SUMMARY_ID}
              className="max-h-[45vh] min-h-40 text-[13px] leading-5"
              placeholder={t("sessions.handOff.byHand")}
              value={text}
              onChange={(event) => setTyped(event.target.value)}
            />
          )}
          {!writing && summary === null ? (
            <p className="flex flex-wrap items-center gap-2 text-[13px] text-text-secondary">
              {t("sessions.handOff.unwritten", { cli })}
              <Button size="xs" variant="outline" onClick={onWrite}>
                {t("sessions.handOff.again")}
              </Button>
            </p>
          ) : null}
        </div>
        <DialogFooter className="items-center sm:justify-between">
          <AgentPicker
            value={agent.providerSlug}
            onChange={(providerSlug) => setAgent({ ...agent, providerSlug })}
            open={picking}
            onOpenChange={setPicking}
          />
          <div className="flex gap-2">
            <Button variant="ghost" onClick={onClose}>
              {t("common.cancel")}
            </Button>
            <Button disabled={writing || go.isPending || text.trim() === ""} onClick={begin}>
              {t("sessions.handOff.begin")}
            </Button>
          </div>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
