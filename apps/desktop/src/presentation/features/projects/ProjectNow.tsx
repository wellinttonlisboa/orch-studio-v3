import {
  ChevronRight,
  CircleCheck,
  CircleHelp,
  CircleX,
  FolderPlus,
  type LucideIcon,
  TriangleAlert,
} from "lucide-react";
import { type ComponentProps, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectRow } from "@/domain/project/projectRow";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { Spinner } from "@/presentation/components/ui/spinner";
import { useHealthWords } from "@/presentation/features/project-health/useHealthWords";
import { ProjectAnswers } from "@/presentation/features/projects/answers/ProjectAnswers";
import { type ProjectState, projectState } from "@/presentation/features/projects/projectState";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useNow } from "@/presentation/hooks/useNow";
import { useOpenWork } from "@/presentation/hooks/useOpenWork";
import { cn } from "@/presentation/lib/cn";

type Look = { icon: LucideIcon; tone: string; frame: string; dot: string };

const QUIET = "border-border-hairline bg-surface-docked/50";
const YOU = "border-status-amber/25 bg-status-amber/8 hover:border-status-amber/50";

const LOOKS: Record<Exclude<ProjectState["kind"], "working">, Look> = {
  waiting: { icon: CircleHelp, tone: "text-status-amber", frame: YOU, dot: "bg-status-amber" },
  problems: { icon: TriangleAlert, tone: "text-status-amber", frame: YOU, dot: "bg-status-amber" },
  health: { icon: TriangleAlert, tone: "text-status-amber", frame: YOU, dot: "bg-status-amber" },
  notPrepared: { icon: FolderPlus, tone: "text-text-primary", frame: QUIET, dot: "bg-text-muted" },
  fine: { icon: CircleCheck, tone: "text-text-primary", frame: QUIET, dot: "bg-status-emerald" },
};

const BROKEN: Look = {
  icon: CircleX,
  tone: "text-status-rose",
  frame: "border-status-rose/25 bg-status-rose/8 hover:border-status-rose/50",
  dot: "bg-status-rose",
};

type ProjectNowProps = {
  row: ProjectRow;
  /** Without its own frame, in a table. */
  short?: boolean;
  onCheck: () => void;
};

/** What matters most about a project now, and the way to act on it. */
export function ProjectNow({ row, short = false, onCheck }: ProjectNowProps) {
  const { t } = useTranslation();
  const words = useHealthWords();
  const [answering, setAnswering] = useState(false);
  const { project, entry, standing } = row;
  const state = projectState(entry, standing);
  if (state.kind === "working") {
    return <AtWork row={row} short={short} />;
  }
  const broken = state.kind === "problems" && entry.doctor.failCount > 0;
  const { icon: Icon, tone, frame, dot } = broken ? BROKEN : LOOKS[state.kind];
  const title =
    state.kind === "problems" || state.kind === "health"
      ? words(entry.doctor)
      : t(`projects.state.${state.kind}`, { count: state.count });
  const text = () => {
    if (state.kind === "waiting") {
      return standing.waiting[0]?.title;
    }
    return state.kind === "problems" || state.kind === "health"
      ? t(`health.check.${entry.doctor.worst}.problem`)
      : t(`projects.now.${state.kind}`);
  };
  const line = {
    short,
    tone,
    frame,
    title,
    text: text(),
    mark: short ? (
      <span className={cn("size-2 rounded-full", dot)} />
    ) : (
      <Icon className={cn("size-[17px]", state.kind === "fine" ? "text-status-emerald" : tone)} />
    ),
  };
  if (state.kind === "waiting") {
    return (
      <Popover open={answering} onOpenChange={setAnswering}>
        <PopoverTrigger asChild>
          <Line {...line} acts data-testid="hub-project-waiting" />
        </PopoverTrigger>
        <PopoverContent
          align="start"
          sideOffset={8}
          className="w-[min(480px,92vw)] rounded-xl p-0"
          aria-label={title}
        >
          <ProjectAnswers
            project={project}
            items={standing.waiting}
            onClose={() => setAnswering(false)}
          />
        </PopoverContent>
      </Popover>
    );
  }
  return <Line {...line} acts={state.kind === "problems"} onClick={onCheck} />;
}

/** The agent that works, or how many when there are more. */
function AtWork({ row: { standing }, short }: { row: ProjectRow; short: boolean }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const now = useNow(true);
  const open = useOpenWork();
  const [first] = standing.working;
  if (!first) {
    return null;
  }
  const { run, title, projectId, conversationId } = first;
  const many = standing.working.length;
  return (
    <Line
      short={short}
      acts
      tone="text-status-blue"
      frame="border-status-blue/25 bg-status-blue/8 hover:border-status-blue/50"
      mark={
        short ? (
          <Spinner className="size-3 text-status-blue" />
        ) : (
          <CliLogo slug={run.providerSlug} className="size-[26px]" />
        )
      }
      title={
        many > 1
          ? t("projects.state.working", { count: many })
          : t("projects.now.working", { agent: cliName(run.providerSlug) })
      }
      text={[title, formats.duration(Math.max(0, now - run.startedAtUnixMs))]
        .filter(Boolean)
        .join(" · ")}
      aside={<Spinner className="size-3.5 text-status-blue" />}
      onClick={() => open({ projectId, conversationId, cardId: run.cardId })}
    />
  );
}

type LineProps = ComponentProps<"button"> & {
  short: boolean;
  /** Whether a click does something. */
  acts: boolean;
  mark: ReactNode;
  tone: string;
  frame: string;
  title: string;
  text: string | undefined;
  aside?: ReactNode;
};

function Line({ short, acts, mark, tone, frame, title, text, aside, ...props }: LineProps) {
  const className = cn(
    "flex w-full min-w-0 items-center text-left",
    short
      ? "gap-2.5 rounded"
      : ["h-[50px] gap-3 rounded-[10px] border px-3 transition-colors", frame],
  );
  const inside = (
    <>
      <span
        className={cn("flex shrink-0 justify-center", short ? "w-3.5" : "w-[26px]")}
        aria-hidden
      >
        {mark}
      </span>
      <span className="min-w-0 flex-1">
        <span className={cn("block truncate text-[13px] font-semibold", tone)}>{title}</span>
        <span className="block truncate text-xs text-text-secondary">{text}</span>
      </span>
      {short
        ? null
        : (aside ??
          (acts ? <ChevronRight className="size-4 shrink-0 text-text-muted" aria-hidden /> : null))}
    </>
  );
  return acts ? (
    <button type="button" className={className} {...props}>
      {inside}
    </button>
  ) : (
    <div className={className}>{inside}</div>
  );
}
