import type { TFunction } from "i18next";
import {
  BookOpen,
  Bot,
  Brain,
  CircleAlert,
  CircleHelp,
  FileDiff,
  FileText,
  FoldVertical,
  Globe,
  type LucideIcon,
  Plug,
  Search,
  SquareTerminal,
  Wrench,
} from "lucide-react";
import { memo, type ReactNode, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import {
  type AgentItem,
  type AgentRequestAnswer,
  waitsForPerson,
} from "@/domain/agentRun/agentRun";
import { runTimeline, type TimelineEntry } from "@/domain/agentRun/agentRunTimeline";
import { KNOWLEDGE_SERVER, readFoundPieces } from "@/domain/knowledge/knownPiece";
import { AgentAnswer } from "@/presentation/components/agent-run/AgentAnswer";
import { AgentRequestCard } from "@/presentation/components/agent-run/AgentRequestCard";
import { FileChanges } from "@/presentation/components/agent-run/FileChanges";
import { LineCounts } from "@/presentation/components/agent-run/LineCounts";
import { TimelineRow } from "@/presentation/components/agent-run/TimelineRow";
import { FoundPieces } from "@/presentation/features/knowledge/FoundPieces";
import { useFormats } from "@/presentation/hooks/useFormats";

/** How to answer what the agent asks. Without it, it can only be read. */
export type AnswerItem = {
  busy: boolean;
  send: (itemId: string, answer: AgentRequestAnswer) => void;
};

/** What the agent did, in order. */
export function TimelineEntries({
  entries,
  answer,
}: {
  entries: TimelineEntry[];
  answer?: AnswerItem;
}) {
  return entries.map((entry) => {
    switch (entry.type) {
      case "explored":
        return <ExploredRow key={entry.id} items={entry.items} state={entry.state} />;
      case "unknown":
        return <UnknownRow key={entry.id} items={entry.items} state={entry.state} />;
      default:
        if (answer && waitsForPerson(entry.item)) {
          const { id } = entry.item;
          return (
            <AgentRequestCard
              key={entry.id}
              item={entry.item}
              busy={answer.busy}
              onAnswer={(own) => answer.send(id, own)}
            />
          );
        }
        return <ItemRow key={entry.id} item={entry.item} subitems={entry.children} />;
    }
  });
}

type GroupProps = Pick<Extract<TimelineEntry, { type: "explored" }>, "items" | "state">;

function ExploredRow({ items, state }: GroupProps) {
  const { t } = useTranslation();
  const reads = items.filter((item) => item.kind.type === "file_read").length;
  const searches = items.length - reads;
  const subjects = items.map((item) => {
    if (item.kind.type === "file_read") {
      return item.kind.path.split("/").at(-1) ?? item.kind.path;
    }
    return item.kind.type === "search" ? item.kind.query : "";
  });
  const said = [
    reads > 0 ? t("cardJourney.run.read", { count: reads }) : null,
    searches > 0 ? t("cardJourney.run.searched", { count: searches }) : null,
  ].filter((part) => part !== null);
  const label = said.join(` ${t("cardJourney.run.and")} `);
  return (
    <TimelineRow
      icon={Search}
      label={label.charAt(0).toLocaleUpperCase() + label.slice(1)}
      detail={[...new Set(subjects)].slice(0, 3).join(", ")}
      state={state}
    >
      <ul className="space-y-0.5 font-mono text-xs text-text-secondary">
        {items.map((item) => (
          <li key={item.id} className="truncate">
            {item.kind.type === "file_read" ? item.kind.path : null}
            {item.kind.type === "search" ? item.kind.query : null}
          </li>
        ))}
      </ul>
    </TimelineRow>
  );
}

function UnknownRow({ items, state }: GroupProps) {
  const { t } = useTranslation();
  const lines = items.map((item) => (item.kind.type === "unknown" ? item.kind.line : ""));
  return (
    <TimelineRow
      icon={SquareTerminal}
      label={t("cardJourney.run.item.unknown")}
      detail={lines[0]}
      code
      state={state}
    >
      <Output text={lines.join("\n")} />
    </TimelineRow>
  );
}

function Output({ text, grows = false }: { text: string; grows?: boolean }) {
  const box = useRef<HTMLPreElement>(null);
  // The last lines tell where a command is.
  useEffect(() => {
    if (grows && box.current && text) {
      box.current.scrollTop = box.current.scrollHeight;
    }
  }, [grows, text]);
  return (
    <pre
      ref={box}
      className="max-h-72 overflow-auto rounded-md border border-border-hairline bg-surface-docked px-2.5 py-2 font-mono text-xs leading-[18px] whitespace-pre-wrap text-text-secondary"
    >
      {text}
    </pre>
  );
}

/** What was answered to an action, and why it was refused. */
function Said({ item }: { item: AgentItem }) {
  const { t } = useTranslation();
  const output = item.output.trim();
  const decision = decisionOf(item);
  return (
    <>
      {decision ? <p className="text-[13px] text-text-secondary">{t(decision)}</p> : null}
      {output ? <Output text={output} grows={item.state === "in_progress"} /> : null}
    </>
  );
}

const DECISIONS = {
  allow_once: "cardJourney.run.allowedOnce",
  allow_for_run: "cardJourney.run.allowedForRun",
  deny: "cardJourney.run.refusedByYou",
  leave_to_agent: "cardJourney.run.leftToAgent",
} as const;

/** Who decided about an action: the person, or the permissions of the agent. */
function decisionOf(item: AgentItem): string | null {
  const said = item.request?.answer;
  if (said && said.type !== "answer") {
    return DECISIONS[said.type];
  }
  return item.state === "declined" ? "cardJourney.run.declined" : null;
}

/** Each question with what the person answered. */
function Answers({ item }: { item: AgentItem }) {
  const { t } = useTranslation();
  const { ask, answer } = item.request ?? {};
  if (ask?.type !== "questions") {
    return <Said item={item} />;
  }
  const decision = decisionOf(item);
  return (
    <>
      <dl className="space-y-2 text-[13px]">
        {ask.questions.map((question) => {
          const answers = answer?.type === "answer" ? answer.answers : [];
          const words = answers.find((own) => own.questionId === question.id)?.words ?? [];
          return (
            <div key={question.id}>
              <dt className="text-text-secondary">{question.text}</dt>
              {words.length > 0 ? <dd className="font-medium">{words.join(", ")}</dd> : null}
            </div>
          );
        })}
      </dl>
      {decision ? <p className="text-[13px] text-text-secondary">{t(decision)}</p> : null}
    </>
  );
}

type Row = {
  icon: LucideIcon;
  label: string;
  detail?: ReactNode;
  code?: boolean;
  aside?: ReactNode;
  body?: ReactNode;
  startsOpen?: boolean;
};

const ItemRow = memo(function ItemRow({
  item,
  subitems,
}: {
  item: AgentItem;
  subitems: AgentItem[];
}) {
  const { t } = useTranslation();
  const formats = useFormats();
  if (item.kind.type === "message") {
    return <AgentAnswer text={item.kind.text} />;
  }
  const took = (item.finishedAtUnixMs ?? 0) - item.startedAtUnixMs;
  // Most actions take no time worth telling.
  const duration = took >= 1_000 ? formats.duration(took) : null;
  const { body, ...row } = rowOf(item, subitems, duration, t, formats.compact);
  return (
    <TimelineRow {...row} state={item.state}>
      {body}
    </TimelineRow>
  );
});

function rowOf(
  item: AgentItem,
  subitems: AgentItem[],
  duration: string | null,
  t: TFunction,
  compact: (tokens: number) => string,
): Row {
  const { kind, state } = item;
  const said = item.output.trim() || decisionOf(item) ? <Said item={item} /> : null;
  const facts = (...all: (string | null)[]) => all.filter((fact) => fact !== null).join(" · ");
  switch (kind.type) {
    case "reasoning":
      return {
        icon: Brain,
        label: t("cardJourney.run.item.reasoning"),
        body: <AgentAnswer text={kind.text} quiet />,
      };
    case "command":
      return {
        icon: SquareTerminal,
        label: t(`cardJourney.run.command.${state}`),
        detail: kind.command,
        code: true,
        aside: facts(
          duration,
          kind.exitCode ? t("cardJourney.run.exitCode", { code: kind.exitCode }) : null,
        ),
        body: said,
        startsOpen: state === "declined" || state === "in_progress",
      };
    case "file_change": {
      const [one] = kind.files.length === 1 ? kind.files : [];
      return {
        icon: FileDiff,
        label:
          state === "completed"
            ? t(`cardJourney.run.file.${one?.kind ?? "modified"}`)
            : t(`cardJourney.run.change.${state}`),
        detail: one?.path ?? t("cardJourney.run.files", { count: kind.files.length }),
        code: one !== undefined,
        aside: one ? <LineCounts added={one.added} removed={one.removed} /> : null,
        body: state === "completed" ? <FileChanges files={kind.files} /> : said,
        startsOpen: state === "declined",
      };
    }
    case "web":
      return {
        icon: Globe,
        label: t("cardJourney.run.item.web"),
        detail: kind.query,
        aside: duration,
        body: said,
      };
    case "mcp_tool": {
      if (kind.server === KNOWLEDGE_SERVER) {
        const found = readFoundPieces(item.output);
        return {
          icon: BookOpen,
          label: t("cardJourney.run.item.knowledge"),
          detail: kind.query,
          aside: facts(
            found ? t("cardJourney.run.found", { count: found.length }) : null,
            duration,
          ),
          body: found ? <FoundPieces pieces={found} /> : said,
        };
      }
      const detail = facts(kind.tool, kind.query || null);
      return { icon: Plug, label: kind.server, detail, aside: duration, body: said };
    }
    case "subagent":
      return {
        icon: Bot,
        label: t("cardJourney.run.item.subagent"),
        detail: kind.task,
        aside: facts(
          subitems.length > 0 ? t("cardJourney.run.actions", { count: subitems.length }) : null,
          duration,
        ),
        body:
          subitems.length > 0 || said ? (
            <>
              <TimelineEntries
                entries={runTimeline(subitems.map((own) => ({ ...own, parentId: null })))}
              />
              {said}
            </>
          ) : null,
      };
    case "tool":
      return {
        icon: Wrench,
        label: kind.name,
        detail: kind.subject,
        aside: duration,
        body: said,
      };
    case "question":
      return {
        icon: CircleHelp,
        label: t("cardJourney.run.item.question"),
        detail: kind.texts.join(" · "),
        body: <Answers item={item} />,
        startsOpen: true,
      };
    // Alone only when the person was asked about it.
    case "file_read":
      return {
        icon: FileText,
        label: t("cardJourney.run.item.read"),
        detail: kind.path,
        code: true,
        body: said,
      };
    case "search":
      return {
        icon: Search,
        label: t("cardJourney.run.item.search"),
        detail: kind.query,
        body: said,
      };
    case "context_compaction":
      return {
        icon: FoldVertical,
        label: t("cardJourney.run.item.compaction"),
        detail:
          kind.before !== null && kind.after !== null
            ? t("cardJourney.run.compactionTokens", {
                before: compact(kind.before),
                after: compact(kind.after),
              })
            : t("cardJourney.run.compactionDetail"),
      };
    case "error":
      return {
        icon: CircleAlert,
        label: t("cardJourney.run.item.error"),
        detail: kind.message.split("\n")[0],
        body: kind.message.includes("\n") ? <Output text={kind.message} /> : null,
        startsOpen: true,
      };
    // These have a row of their own above, or a place of their own.
    case "message":
    case "plan":
    case "unknown":
      return { icon: Wrench, label: kind.type };
  }
}
