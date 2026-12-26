import { MessageSquarePlus } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  useCreateSessionCheckpoint,
  useSessionCheckpoints,
} from "@/application/useCases/sessionDurable/useSessionCheckpoints";
import type { SessionCheckpoint } from "@/domain/sessionDurable/sessionDurable";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/presentation/components/ui/tooltip";
import { SessionRewindDialog } from "@/presentation/features/sessions/SessionRewindDialog";

type SessionDurableToolbarProps = {
  sessionId: string;
  sideChatOpen: boolean;
  onToggleSideChat: () => void;
};

export function SessionDurableToolbar({
  sessionId,
  sideChatOpen,
  onToggleSideChat,
}: SessionDurableToolbarProps) {
  const { t } = useTranslation();
  const checkpointsQuery = useSessionCheckpoints(sessionId);
  const createCheckpoint = useCreateSessionCheckpoint(sessionId);
  const [label, setLabel] = useState("");
  const [rewindTarget, setRewindTarget] = useState<SessionCheckpoint | null>(null);
  const [rewindOpen, setRewindOpen] = useState(false);

  const shortcutLabel =
    typeof navigator !== "undefined" && /Mac/i.test(navigator.platform) ? "⌘⌥S" : "Ctrl+Alt+S";

  return (
    <TooltipProvider>
      <div
        className="space-y-3 border-b border-border-hairline px-4 py-3"
        data-testid="session-durable-toolbar"
      >
        <div className="flex flex-wrap items-center gap-2">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                type="button"
                size="sm"
                variant={sideChatOpen ? "secondary" : "outline"}
                className="gap-2"
                data-testid="sessions-side-chat-toggle"
                onClick={onToggleSideChat}
              >
                <MessageSquarePlus className="size-4" aria-hidden />
                {t("sessions.sideChat.toggle")}
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t("sessions.sideChat.shortcut", { shortcut: shortcutLabel })}
            </TooltipContent>
          </Tooltip>
          <Input
            value={label}
            onChange={(event) => setLabel(event.target.value)}
            placeholder={t("sessions.checkpoints.labelPlaceholder")}
            className="h-8 w-40"
          />
          <Button
            type="button"
            size="sm"
            disabled={createCheckpoint.isPending}
            data-testid="sessions-checkpoint-create"
            onClick={() =>
              void createCheckpoint.mutateAsync(label.trim() || undefined).then(() => setLabel(""))
            }
          >
            {t("sessions.checkpoints.create")}
          </Button>
        </div>
        <ScrollArea className="max-h-28">
          <ul className="space-y-1" data-testid="sessions-checkpoints-list">
            {(checkpointsQuery.data ?? []).map((checkpoint) => (
              <li key={checkpoint.id} className="flex items-center justify-between gap-2 text-xs">
                <span className="truncate tabular-nums">
                  #{checkpoint.turnIndex} · {checkpoint.label || checkpoint.id}
                </span>
                <Button
                  type="button"
                  size="sm"
                  variant="ghost"
                  onClick={() => {
                    setRewindTarget(checkpoint);
                    setRewindOpen(true);
                  }}
                >
                  {t("sessions.rewind.action")}
                </Button>
              </li>
            ))}
          </ul>
        </ScrollArea>
        <SessionRewindDialog
          sessionId={sessionId}
          checkpoint={rewindTarget}
          open={rewindOpen}
          onOpenChange={setRewindOpen}
        />
      </div>
    </TooltipProvider>
  );
}
