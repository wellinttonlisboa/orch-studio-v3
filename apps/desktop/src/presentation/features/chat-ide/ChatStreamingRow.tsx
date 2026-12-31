import { useTranslation } from "react-i18next";

type ChatStreamingRowProps = {
  agent: string;
  detail: string;
};

/** The agent is still writing. */
export function ChatStreamingRow({ agent, detail }: ChatStreamingRowProps) {
  const { t } = useTranslation();
  return (
    <div
      className="flex items-center gap-1.5 px-0.5 text-[11px] font-medium text-accent-brand"
      data-testid="chat-ide-streaming"
    >
      <span className="inline-flex items-center gap-0.5" aria-hidden>
        <span className="size-1 rounded-full bg-accent-brand" />
        <span className="size-1 rounded-full bg-accent-brand/55" />
        <span className="size-1 rounded-full bg-accent-brand/30" />
      </span>
      <span>
        {detail
          ? t("chatIde.streaming", { agent, detail })
          : t("chatIde.streamingPlain", { agent })}
      </span>
    </div>
  );
}
