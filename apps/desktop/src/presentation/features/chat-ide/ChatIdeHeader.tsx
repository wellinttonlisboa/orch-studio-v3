import { Square } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ContextWindow } from "@/domain/agentRun/contextWindow";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Segmented } from "@/presentation/components/ui/segmented";
import { ChatContextMeter } from "@/presentation/features/chat-ide/ChatContextMeter";

type ChatIdeHeaderProps = {
  title: string;
  stage: string;
  context: ContextWindow | null;
  running: boolean;
  stopping: boolean;
  mode: "chat" | "terminal";
  onStop: () => void;
  onMode: (mode: "chat" | "terminal") => void;
};

/** Title, stage, context, Stop, and Chat | Terminal. */
export function ChatIdeHeader({
  title,
  stage,
  context,
  running,
  stopping,
  mode,
  onStop,
  onMode,
}: ChatIdeHeaderProps) {
  const { t } = useTranslation();
  return (
    <div
      className="flex h-8 shrink-0 items-center justify-between border-b border-border-hairline bg-surface-canvas px-3 text-[11.5px] text-text-muted"
      data-testid="chat-ide-header"
    >
      <div className="flex min-w-0 items-center gap-2">
        <span className="truncate font-semibold text-text-primary">{title}</span>
        <Badge className="rounded bg-accent-muted px-1.5 py-0 text-[10.5px] font-medium text-accent-brand">
          {stage}
        </Badge>
        <ChatContextMeter context={context} />
      </div>
      <div className="flex items-center gap-1.5">
        {running ? (
          <Button
            type="button"
            variant="outline"
            size="xs"
            className="h-[22px] border-status-rose/40 bg-status-rose/10 px-2 text-[10.5px] font-semibold text-status-rose"
            disabled={stopping}
            onClick={onStop}
            data-testid="chat-ide-stop"
          >
            <Square className="size-2.5" aria-hidden />
            {t("chatIde.stop")}
          </Button>
        ) : null}
        <Segmented
          label={t("chatIde.mode")}
          value={mode}
          onChange={onMode}
          data-testid="chat-ide-mode"
          options={[
            { value: "chat", label: t("chatIde.chat") },
            { value: "terminal", label: t("chatIde.terminal") },
          ]}
        />
      </div>
    </div>
  );
}
