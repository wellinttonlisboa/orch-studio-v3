import { ArrowUp, CircleAlert, CircleCheck, CircleHelp, Clock } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { type AgentStanding, situationOf, versionsToShow } from "@/domain/agent/agentUpdate";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import { Spinner } from "@/presentation/components/ui/spinner";
import { HomeRow } from "@/presentation/features/home/HomeRow";
import { cn } from "@/presentation/lib/cn";

type AgentVersionRowProps = {
  agent: DetectedAgent;
  /** Undefined while nobody answered, or for a CLI that nobody publishes. */
  standing: AgentStanding | undefined;
  /** The versions are being asked. */
  looking: boolean;
  busy: boolean;
  onUpdate: () => void;
  onGiveUp: () => void;
  onCheck: () => void;
  onShow: () => void;
};

const ICON = "size-3.5 shrink-0";

const LOOKS = {
  up_to_date: { tone: "text-status-emerald", icon: <CircleCheck className={ICON} aria-hidden /> },
  outdated: { tone: "text-status-amber", icon: <ArrowUp className={ICON} aria-hidden /> },
  unknown: { tone: "text-text-muted", icon: <CircleHelp className={ICON} aria-hidden /> },
  waiting: { tone: "text-text-muted", icon: <Clock className={ICON} aria-hidden /> },
  running: { tone: "text-status-blue", icon: <Spinner /> },
  failed: { tone: "text-status-rose", icon: <CircleAlert className={ICON} aria-hidden /> },
};

/** A CLI, its version, and what can be done about it now. */
export function AgentVersionRow(props: AgentVersionRowProps) {
  const { agent, standing, looking, busy } = props;
  const { t } = useTranslation();
  if (!standing) {
    return (
      <HomeRow
        mark={<CliLogo slug={agent.kind} />}
        title={agent.displayName}
        text={agent.version ?? agent.executablePath}
      >
        {looking ? (
          <span className="flex items-center gap-1.5 text-xs text-text-muted">
            <Spinner />
            {t("agentUpdates.checking")}
          </span>
        ) : null}
      </HomeRow>
    );
  }
  const situation = situationOf(standing);
  const { tone, icon } = LOOKS[situation];
  const [installed, latest] = versionsToShow(standing);
  const version = (
    <>
      {installed}
      {latest && standing.standing === "outdated" ? (
        <>
          <span className="text-text-muted"> → </span>
          <strong className="font-semibold text-text-primary">{latest}</strong>
        </>
      ) : null}
    </>
  );
  return (
    <HomeRow
      mark={<CliLogo slug={agent.kind} />}
      title={agent.displayName}
      text={
        <>
          <span className="lg:hidden">{version} · </span>
          <Explanation agent={agent} standing={standing} />
        </>
      }
      data-testid={`agent-version-${agent.kind}`}
    >
      <span className="hidden w-64 shrink-0 text-xs text-text-secondary tabular-nums lg:block">
        {version}
      </span>
      <span
        className={cn(
          "hidden shrink-0 items-center gap-1.5 text-xs font-medium sm:flex",
          // Without a button beside it, it takes that place too, and ends where the buttons end.
          situation === "up_to_date" ? "justify-end lg:w-[23.75rem]" : "w-44",
          tone,
        )}
      >
        {icon}
        {situation === "waiting" && standing.atWork > 0
          ? t("agentUpdates.waitsFor", { count: standing.atWork })
          : t(`agentUpdates.situation.${situation}`)}
      </span>
      {situation === "up_to_date" ? null : (
        <span className="flex shrink-0 justify-end gap-1 sm:min-w-48">
          <Actions {...props} standing={standing} busy={busy} />
        </span>
      )}
    </HomeRow>
  );
}

/** How it was installed, or what is to know of the update. */
function Explanation({ agent, standing }: { agent: DetectedAgent; standing: AgentStanding }) {
  const { t } = useTranslation();
  const { update, command, installer } = standing;
  const situation = situationOf(standing);
  if (situation === "running") {
    return command;
  }
  if (situation === "waiting") {
    return t(standing.atWork > 0 ? "agentUpdates.afterWork" : "agentUpdates.afterOthers");
  }
  if (update?.failure) {
    const { code, subject } = update.failure;
    return t([`errors.${code}`, "errors.unexpected"], { subject });
  }
  if (situation === "unknown") {
    return t("agentUpdates.noAnswer");
  }
  return t(`agentUpdates.installer.${installer}`, { name: agent.displayName });
}

function Actions(props: AgentVersionRowProps & { standing: AgentStanding }): ReactNode {
  const { standing, looking, busy, onUpdate, onGiveUp, onCheck, onShow } = props;
  const { t } = useTranslation();
  const { command, updatesHere } = standing;
  const button = (name: string, onClick: () => void, quiet = false) => (
    <Button
      size="sm"
      variant={quiet ? "ghost" : "docked"}
      className="text-xs"
      disabled={busy || looking}
      onClick={onClick}
    >
      {t(`agentUpdates.action.${name}`)}
    </Button>
  );
  switch (situationOf(standing)) {
    case "up_to_date":
      return null;
    case "unknown":
      return button("check", onCheck);
    case "waiting":
      return button("cancel", onGiveUp, true);
    case "running":
      return button("output", onShow, true);
    case "failed":
      return (
        <>
          {button("output", onShow, true)}
          {button("retry", onUpdate)}
        </>
      );
    case "outdated":
      if (updatesHere) {
        return button("update", onUpdate);
      }
      return command
        ? button("copy", () => {
            void navigator.clipboard.writeText(command);
            toast.success(t("agentUpdates.copied"));
          })
        : null;
  }
}
