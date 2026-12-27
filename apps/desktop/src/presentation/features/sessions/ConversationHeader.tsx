import { useNavigate } from "@tanstack/react-router";
import { EllipsisVertical, MessageSquareShare, Square, Trash2 } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useDeleteAgentSession } from "@/application/useCases/agentSession/useDeleteAgentSession";
import { useStopAgentSession } from "@/application/useCases/agentSession/useStopAgentSession";
import type { AgentRunOutput } from "@/domain/agentRun/agentRun";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import { RunStatus } from "@/presentation/components/agent-run/RunStatus";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";

type ConversationHeaderProps = {
  projectId: string;
  session: AgentSession;
  /** The run that was followed last. */
  output: AgentRunOutput | null;
  /** Goes on with the work in another conversation. */
  onHandOff: () => void;
};

export function ConversationHeader({
  projectId,
  session,
  output,
  onHandOff,
}: ConversationHeaderProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const stop = useStopAgentSession(projectId, session.id);
  const remove = useDeleteAgentSession(projectId);
  const [asksToDelete, setAsksToDelete] = useState(false);
  const working = session.run !== null;
  return (
    <header className="flex h-[52px] shrink-0 items-center gap-2.5 border-b border-border-hairline px-[18px]">
      <h1 className="min-w-0 flex-1 truncate text-base font-semibold" title={session.title}>
        {session.title}
      </h1>
      {output ? <RunStatus output={output} /> : null}
      {working ? (
        <Button
          size="sm"
          variant="outline"
          className="border-status-rose/40 text-status-rose hover:bg-status-rose/10 hover:text-status-rose dark:border-status-rose/40"
          disabled={stop.isPending}
          data-testid="sessions-stop"
          onClick={() => stop.mutate()}
        >
          <Square aria-hidden />
          {t("sessions.stop")}
        </Button>
      ) : null}
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button size="icon-sm" variant="ghost" aria-label={t("sessions.more")}>
            <EllipsisVertical aria-hidden />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem
            disabled={working || session.messages.length === 0}
            onSelect={onHandOff}
          >
            <MessageSquareShare aria-hidden />
            {t("sessions.handOff.action")}
          </DropdownMenuItem>
          <DropdownMenuItem
            variant="destructive"
            disabled={working}
            onSelect={() => setAsksToDelete(true)}
          >
            <Trash2 aria-hidden />
            {t("sessions.delete")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <Dialog open={asksToDelete} onOpenChange={setAsksToDelete}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("sessions.deleteTitle", { title: session.title })}</DialogTitle>
            <DialogDescription>
              {t(session.copyBranch ? "sessions.deleteWithCopyText" : "sessions.deleteText")}
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="outline" onClick={() => setAsksToDelete(false)}>
              {t("common.cancel")}
            </Button>
            <Button
              variant="destructive"
              disabled={remove.isPending}
              onClick={() =>
                remove.mutate(session.id, { onSuccess: () => navigate({ to: "/sessions" }) })
              }
            >
              {t("sessions.delete")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </header>
  );
}
