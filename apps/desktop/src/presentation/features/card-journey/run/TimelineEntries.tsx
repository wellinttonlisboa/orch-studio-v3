import type { TFunction } from "i18next";
import {
  Bot,
  Brain,
  CircleAlert,
  FileDiff,
  FoldVertical,
  Globe,
  type LucideIcon,
  Plug,
  Search,
  SquareTerminal,
  Wrench,
} from "lucide-react";
import { memo, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { AgentItem, FileChange } from "@/domain/board/agentRun";
import { runTimeline, type TimelineEntry } from "@/domain/board/agentRunTimeline";
import { AgentAnswer } from "@/presentation/features/card-journey/run/AgentAnswer";
import { DiffLines } from "@/presentation/features/card-journey/run/DiffLines";
import { LineCounts } from "@/presentation/features/card-journey/run/LineCounts";
import { TimelineRow } from "@/presentation/features/card-journey/run/TimelineRow";
import { useFormats } from "@/presentation/hooks/useFormats";

/** What the agent did, in order. */
export function TimelineEntries({ entries }: { entries: TimelineEntry[] }) {
  return entries.map((entry) => {
    switch (entry.type) {
      case "explored":
        return <ExploredRow key={entry.id} items={entry.items} state={entry.state} />;
      case "unknown":
        return <UnknownRow key={entry.id} items={entry.items} state={entry.state} />;
      default:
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

function Output({ text }: { text: string }) {
  return (
    <pre className="max-h-72 overflow-auto rounded-md border border-border-hairline bg-surface-docked px-2.5 py-2 font-mono text-xs leading-[18px] whitespace-pre-wrap text-text-secondary">
      {text}
    </pre>
  );
}

function Changes({ files }: { files: FileChange[] }) {
  const { t } = useTranslation();
  return files.map((file) => (
    <div key={file.path} className="space-y-1.5">
      {files.length > 1 ? (
        <div className="flex items-center gap-2 font-mono text-xs text-text-secondary">
          <span className="truncate">{file.path}</span>
          <LineCounts added={file.added} removed={file.removed} />
        </div>
      ) : null}
      {file.lines.length > 0 ? (
        <DiffLines lines={file.lines} className="max-h-80" />
      ) : (
        <p className="text-xs text-text-muted">{t("cardJourney.run.noDiff")}</p>
      )}
    </div>
  ));
}

/** What was answered to an action, and why it was refused. */
function Said({ item }: { item: AgentItem }) {
  const { t } = useTranslation();
  const output = item.output.trim();
  return (
    <>
      {item.state === "declined" ? (
        <p className="text-[13px] text-text-secondary">{t("cardJourney.run.declined")}</p>
      ) : null}
      {output ? <Output text={output} /> : null}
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
  const { body, ...row } = rowOf(item, subitems, duration, t);
  return (
    <TimelineRow {...row} state={item.state}>
      {body}
    </TimelineRow>
  );
});

function rowOf(item: AgentItem, subitems: AgentItem[], duration: string | null, t: TFunction): Row {
  const { kind, state } = item;
  const said = item.output.trim() || state === "declined" ? <Said item={item} /> : null;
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
        startsOpen: state === "declined",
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
        body: state === "completed" ? <Changes files={kind.files} /> : said,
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
    case "mcp_tool":
      return { icon: Plug, label: kind.server, detail: kind.tool, aside: duration, body: said };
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
    case "context_compaction":
      return {
        icon: FoldVertical,
        label: t("cardJourney.run.item.compaction"),
        detail: t("cardJourney.run.compactionDetail"),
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
    case "file_read":
    case "search":
    case "unknown":
      return { icon: Wrench, label: kind.type };
  }
}
