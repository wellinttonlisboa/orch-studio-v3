import { useTranslation } from "react-i18next";
import { cn } from "@/presentation/lib/cn";

type ChatIdeModeToggleProps = {
  mode: "chat" | "terminal";
  onMode: (mode: "chat" | "terminal") => void;
};

/** Chat | Terminal control that lives in the card panel header. */
export function ChatIdeModeToggle({ mode, onMode }: ChatIdeModeToggleProps) {
  const { t } = useTranslation();
  return (
    <div
      className="inline-flex items-center rounded-md bg-surface-docked p-0.5"
      data-testid="chat-ide-mode"
      role="tablist"
      aria-label={t("chatIde.mode")}
    >
      {(["chat", "terminal"] as const).map((value) => (
        <button
          key={value}
          type="button"
          role="tab"
          data-testid={`chat-ide-mode-${value}`}
          aria-selected={mode === value}
          className={cn(
            "h-5 rounded px-2 text-[11.5px] font-medium text-text-muted",
            mode === value && "bg-surface-canvas text-text-primary shadow-sm",
          )}
          onClick={() => onMode(value)}
        >
          {t(value === "chat" ? "chatIde.chat" : "chatIde.terminal")}
        </button>
      ))}
    </div>
  );
}
