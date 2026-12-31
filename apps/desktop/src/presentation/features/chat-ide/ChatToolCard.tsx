import { Check, ChevronDown, ChevronRight, FileDiff, Search, Terminal } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { AgentItem } from "@/domain/agentRun/agentRun";
import { readTargets, testsPassed, toolSeconds } from "@/domain/chatIde/chatTranscript";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { ChatEditDiff } from "@/presentation/features/chat-ide/ChatEditDiff";
import { chatDurationLabel } from "@/presentation/features/chat-ide/chatDurationLabel";
import { cn } from "@/presentation/lib/cn";

type ChatToolCardProps =
  | { kind: "read"; items: AgentItem[] }
  | { kind: "edit"; item: AgentItem; defaultOpen?: boolean }
  | { kind: "bash"; item: AgentItem; defaultOpen?: boolean };

function durationLabel(item: AgentItem, locale: string) {
  const seconds = toolSeconds(item);
  return seconds === null ? "" : chatDurationLabel(seconds, locale);
}

/** Collapsible tool-call card. */
export function ChatToolCard(props: ChatToolCardProps) {
  const { t, i18n } = useTranslation();
  const expandedByDefault = props.kind === "read" ? false : (props.defaultOpen ?? true);
  const [open, setOpen] = useState(expandedByDefault);
  const Icon = props.kind === "read" ? Search : props.kind === "edit" ? FileDiff : Terminal;
  const name =
    props.kind === "read"
      ? t("chatIde.readSearch")
      : props.kind === "edit"
        ? t("chatIde.edit")
        : t("chatIde.bash");
  const arg =
    props.kind === "read"
      ? t("chatIde.calls", {
          count: props.items.length,
          targets: readTargets(props.items).join(", "),
        })
      : props.kind === "edit" && props.item.kind.type === "file_change"
        ? (props.item.kind.files[0]?.path ?? "")
        : props.item.kind.type === "command"
          ? props.item.kind.command
          : "";
  const item = props.kind === "read" ? props.items.at(-1) : props.item;
  const added =
    props.kind === "edit" && props.item.kind.type === "file_change"
      ? props.item.kind.files.reduce((sum, file) => sum + (file.added ?? 0), 0)
      : null;
  const removed =
    props.kind === "edit" && props.item.kind.type === "file_change"
      ? props.item.kind.files.reduce((sum, file) => sum + (file.removed ?? 0), 0)
      : null;
  const passed = props.kind === "bash" ? testsPassed(props.item.output) : null;
  const seconds = item ? toolSeconds(item) : null;

  return (
    <Card
      className="gap-0 overflow-hidden rounded-[7px] border border-border-hairline bg-surface-elevated py-0 shadow-none"
      data-testid={`chat-ide-${props.kind}`}
    >
      <Button
        type="button"
        variant="ghost"
        className={cn(
          "h-auto w-full justify-between gap-2 rounded-none bg-surface-docked px-2 py-1 text-[11px] font-normal hover:bg-surface-docked",
          open && "border-b border-border-hairline",
        )}
        aria-expanded={open}
        aria-label={t("chatIde.toolOpen")}
        onClick={() => setOpen((own) => !own)}
      >
        <span className="flex min-w-0 items-center gap-1.5">
          {open ? (
            <ChevronDown className="size-3" aria-hidden />
          ) : (
            <ChevronRight className="size-3" aria-hidden />
          )}
          <Icon className="size-3" aria-hidden />
          <span className="font-semibold text-text-primary">{name}</span>
          <span className="truncate font-mono text-[10.5px] text-text-muted">{arg}</span>
        </span>
        <span className="flex shrink-0 items-center gap-1.5 font-mono text-[10.5px]">
          {added !== null ? (
            <span className="text-status-emerald">{t("chatIde.diffAdd", { count: added })}</span>
          ) : null}
          {removed !== null ? (
            <span className="text-status-rose">{t("chatIde.diffDel", { count: removed })}</span>
          ) : null}
          {passed !== null && seconds !== null ? (
            <span className="inline-flex items-center gap-0.5 font-semibold text-status-emerald">
              <Check className="size-3" aria-hidden />
              {t("chatIde.passed", {
                count: passed,
                duration: chatDurationLabel(seconds, i18n.language),
              })}
            </span>
          ) : props.kind === "edit" ? (
            <span className="inline-flex items-center gap-0.5 font-semibold text-status-emerald">
              <Check className="size-3" aria-hidden />
              {t("chatIde.applied")}
            </span>
          ) : item ? (
            <span className="inline-flex items-center gap-0.5 font-semibold text-status-emerald">
              <Check className="size-3" aria-hidden />
              {durationLabel(item, i18n.language)}
            </span>
          ) : null}
        </span>
      </Button>
      {open && props.kind === "read" ? (
        <ul className="px-2 py-1 font-mono text-[10.5px] text-text-muted">
          {props.items.map((own) => (
            <li key={own.id}>
              {own.kind.type === "file_read"
                ? own.kind.path
                : own.kind.type === "search"
                  ? own.kind.query
                  : own.output}
            </li>
          ))}
        </ul>
      ) : null}
      {open && props.kind === "edit" && props.item.kind.type === "file_change"
        ? props.item.kind.files.map((file) => <ChatEditDiff key={file.path} file={file} />)
        : null}
      {open && props.kind === "bash" ? (
        <pre className="whitespace-pre-wrap bg-surface-docked px-2.5 py-1.5 font-mono text-[10.5px] leading-[1.46] text-text-primary">
          {props.item.output}
        </pre>
      ) : null}
    </Card>
  );
}
