import { Link } from "@tanstack/react-router";
import { ArrowUp, CircleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useAgentUpdates } from "@/application/useCases/agent/useAgentUpdates";
import { isUpdating, readyToUpdate, situationOf } from "@/domain/agent/agentUpdate";
import { CliLogo } from "@/presentation/components/CliLogo";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { Spinner } from "@/presentation/components/ui/spinner";
import { useCliName } from "@/presentation/hooks/useCliName";
import { cn } from "@/presentation/lib/cn";

const LOOKS = {
  failed: {
    frame: "border-status-rose/35 bg-status-rose/8",
    icon: <CircleAlert className="size-4 shrink-0 text-status-rose" aria-hidden />,
  },
  updating: {
    frame: "border-status-blue/35 bg-status-blue/8",
    icon: <Spinner className="size-4 shrink-0" />,
  },
  outdated: {
    frame: "border-status-amber/35 bg-status-amber/8",
    icon: <ArrowUp className="size-4 shrink-0 text-status-amber" aria-hidden />,
  },
};

/** Among the work, the versions take a line, and only when there is something to do. */
export function AgentUpdatesNotice() {
  const { t, i18n } = useTranslation();
  const cliName = useCliName();
  const { updates, ask } = useAgentUpdates();
  const agents = updates.data?.agents ?? [];
  const groups = {
    failed: agents.filter((own) => situationOf(own) === "failed"),
    updating: agents.filter(isUpdating),
    outdated: agents.filter((own) => situationOf(own) === "outdated"),
  };
  const kind = (["failed", "updating", "outdated"] as const).find((own) => groups[own].length > 0);
  if (!kind) {
    return null;
  }
  const told = groups[kind];
  const ready = kind === "outdated" ? readyToUpdate(told) : [];
  const names = new Intl.ListFormat(i18n.language).format(told.map((own) => cliName(own.kind)));
  return (
    <div className="space-y-2" data-testid="agent-updates-notice">
      <div
        className={cn(
          "flex flex-wrap items-center gap-3 rounded-xl border py-2 pr-2 pl-3.5 text-[13px]",
          LOOKS[kind].frame,
        )}
        role="status"
      >
        {LOOKS[kind].icon}
        <span className="flex gap-1">
          {told.map((own) => (
            <CliLogo key={own.kind} slug={own.kind} className="size-6" />
          ))}
        </span>
        <p className="min-w-0 flex-1 text-text-secondary">
          <strong className="font-semibold text-text-primary">
            {t(`agentUpdates.notice.${kind}`, { count: told.length, names })}
          </strong>{" "}
          {ready.length > 0 ? t("agentUpdates.notice.waits") : null}
        </p>
        <Button asChild size="sm" variant="ghost" className="text-xs">
          <Link to="/agents">{t("agentUpdates.notice.see")}</Link>
        </Button>
        {ready.length > 0 ? (
          <Button
            size="sm"
            variant="docked"
            className="text-xs"
            disabled={ask.isPending}
            onClick={() => ask.mutate(ready.map((own) => own.kind))}
          >
            {ready.length > 1
              ? t("agentUpdates.updateMany", { count: ready.length })
              : t("agentUpdates.action.update")}
          </Button>
        ) : null}
      </div>
      {ask.error ? <RequestErrorText error={ask.error} /> : null}
    </div>
  );
}
