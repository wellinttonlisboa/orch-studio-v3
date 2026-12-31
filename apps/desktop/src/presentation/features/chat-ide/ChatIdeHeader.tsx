import { Square } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ContextWindow } from "@/domain/agentRun/contextWindow";
import { Button } from "@/presentation/components/ui/button";
import { ChatContextMeter } from "@/presentation/features/chat-ide/ChatContextMeter";

type ChatIdeHeaderProps = {
  title: string;
  stage: string;
  context: ContextWindow | null;
  running: boolean;
  stopping: boolean;
  onStop: () => void;
};

/** Context and Stop. Title, stage, and Chat | Terminal live in the card panel header. */
export function ChatIdeHeader({
  title,
  stage,
  context,
  running,
  stopping,
  onStop,
}: ChatIdeHeaderProps) {
  const { t } = useTranslation();
  return (
    <div
      className="flex h-8 shrink-0 items-center justify-between border-b border-border-hairline bg-surface-canvas px-3 text-[11.5px] text-text-muted"
      data-testid="chat-ide-header"
    >
      <div className="flex min-w-0 items-center gap-2">
        <span className="sr-only">{title}</span>
        <span className="sr-only">{stage}</span>
        <ChatContextMeter context={context} />
      </div>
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
    </div>
  );
}
