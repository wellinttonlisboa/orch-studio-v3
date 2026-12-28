import { CircleHelp, type LucideIcon, ShieldQuestion } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type {
  AgentAsk,
  AgentItem,
  AgentRequest,
  AgentRequestAnswer,
  RunAllowance,
} from "@/domain/agentRun/agentRun";
import { AskedQuestions } from "@/presentation/components/agent-run/AskedQuestions";
import { FileChanges } from "@/presentation/components/agent-run/FileChanges";
import { Button } from "@/presentation/components/ui/button";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useNow } from "@/presentation/hooks/useNow";

type AgentRequestCardProps = {
  item: AgentItem & { request: AgentRequest };
  /** Whether an answer is on its way. */
  busy: boolean;
  onAnswer: (answer: AgentRequestAnswer) => void;
};

/** What the agent waits for, with every way to answer. */
export function AgentRequestCard({ item, busy, onAnswer }: AgentRequestCardProps) {
  const { t } = useTranslation();
  const { ask, askedAtUnixMs } = item.request;
  if (ask.type === "questions") {
    return (
      <Asked
        icon={CircleHelp}
        title={t("cardJourney.request.title.question", { count: ask.questions.length })}
        since={askedAtUnixMs}
      >
        <AskedQuestions
          questions={ask.questions}
          busy={busy}
          onAnswer={(answers) => onAnswer({ type: "answer", answers })}
          onLeave={() => onAnswer({ type: "leave_to_agent" })}
        />
      </Asked>
    );
  }
  return (
    <Asked icon={ShieldQuestion} title={t(titleOf(item))} since={askedAtUnixMs}>
      <Permission item={item} ask={ask} busy={busy} onAnswer={onAnswer} />
    </Asked>
  );
}

const TITLED = ["command", "file_change", "file_read", "web"];

function titleOf({ kind }: AgentItem): string {
  return `cardJourney.request.title.${TITLED.includes(kind.type) ? kind.type : "other"}`;
}

function Asked({
  icon: Icon,
  title,
  since,
  children,
}: {
  icon: LucideIcon;
  title: string;
  since: number;
  children: ReactNode;
}) {
  const { t } = useTranslation();
  const formats = useFormats();
  const now = useNow(true);
  return (
    <section
      aria-label={title}
      data-testid="agent-request"
      className="my-1.5 space-y-3 rounded-xl border border-status-amber/45 bg-surface-elevated px-4 py-3.5"
    >
      <header className="flex items-center gap-2.5">
        <Icon className="size-4 shrink-0 text-status-amber" aria-hidden />
        <h3 className="min-w-0 flex-1 text-[14.5px] font-semibold">{title}</h3>
        <span className="shrink-0 text-xs text-text-secondary tabular-nums">
          {t("cardJourney.run.waitingFor", { time: formats.duration(Math.max(0, now - since)) })}
        </span>
      </header>
      {children}
    </section>
  );
}

function Permission({
  item,
  ask,
  busy,
  onAnswer,
}: AgentRequestCardProps & { ask: Extract<AgentAsk, { type: "permission" }> }) {
  const { t } = useTranslation();
  return (
    <>
      {ask.reason ? <p className="text-[13px] text-text-secondary">{ask.reason}</p> : null}
      <Subject item={item} />
      <div className="flex flex-wrap gap-2">
        <Button size="sm" disabled={busy} onClick={() => onAnswer({ type: "allow_once" })}>
          {t("cardJourney.request.allowOnce")}
        </Button>
        {ask.forRun.type === "none" ? null : (
          <Button
            size="sm"
            variant="outline"
            disabled={busy}
            onClick={() => onAnswer({ type: "allow_for_run" })}
          >
            {t("cardJourney.request.allowForRun")}
          </Button>
        )}
        <Button
          size="sm"
          variant="ghost"
          disabled={busy}
          onClick={() => onAnswer({ type: "deny" })}
        >
          {t("cardJourney.request.deny")}
        </Button>
      </div>
      <Scope allowance={ask.forRun} />
    </>
  );
}

const CODE =
  "max-h-60 overflow-auto rounded-md border border-border-hairline bg-surface-docked px-2.5 py-2 font-mono text-xs leading-[18px] whitespace-pre-wrap break-all";

/** What the agent wants to do, whole: nobody allows what they cannot read. */
function Subject({ item: { kind } }: { item: AgentItem }) {
  switch (kind.type) {
    case "command":
      return <pre className={CODE}>{kind.command}</pre>;
    case "file_change":
      return <FileChanges files={kind.files} named />;
    case "file_read":
      return <pre className={CODE}>{kind.path}</pre>;
    case "search":
    case "web":
      return <pre className={CODE}>{kind.query}</pre>;
    case "mcp_tool":
      return (
        <pre className={CODE}>
          {[kind.server, kind.tool, kind.query].filter(Boolean).join(" · ")}
        </pre>
      );
    case "tool":
      return <pre className={CODE}>{[kind.name, kind.subject].filter(Boolean).join(" · ")}</pre>;
    case "subagent":
      return <pre className={CODE}>{kind.task}</pre>;
    default:
      return null;
  }
}

/** How far a permission for the whole run goes. */
function Scope({ allowance }: { allowance: RunAllowance }) {
  const { t } = useTranslation();
  if (allowance.type === "none") {
    return null;
  }
  return (
    <p className="text-xs text-text-muted">
      {t(`cardJourney.request.scope.${allowance.type}`)}
      {allowance.type === "matching"
        ? allowance.patterns.map((pattern) => (
            <code key={pattern} className="ml-1.5 font-mono text-text-secondary">
              {pattern}
            </code>
          ))
        : null}
    </p>
  );
}
