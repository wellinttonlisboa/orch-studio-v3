import { RotateCw } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAgentUpdates } from "@/application/useCases/agent/useAgentUpdates";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { readyToUpdate } from "@/domain/agent/agentUpdate";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { AgentUpdateOutput } from "@/presentation/features/agent-updates/AgentUpdateOutput";
import { AgentVersionRow } from "@/presentation/features/agent-updates/AgentVersionRow";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

/** The CLIs of this computer, with the version of each one and the way to update it. */
export function AgentsZone() {
  const { t } = useTranslation();
  const { ago } = useFormats();
  const detected = useDetectedAgents().data;
  const { updates, check, ask, giveUp } = useAgentUpdates();
  const [shown, setShown] = useState<string | null>(null);
  const installed = detected?.agents.filter((own) => own.installed) ?? [];
  const standings = updates.data?.agents ?? [];
  const ready = readyToUpdate(standings);
  const checkedAt = updates.data?.checkedAtUnixMs ?? null;
  const looking = check.isPending || updates.isPending;
  const error = ask.error ?? giveUp.error ?? check.error ?? updates.error;
  if (!detected) {
    return null;
  }
  return (
    <HomeZone
      title={t("agentUpdates.title")}
      aside={
        installed.length > 0 ? (
          <span className="flex items-center gap-3">
            <span className="hidden text-xs text-text-muted sm:block" role="status">
              {looking
                ? t("agentUpdates.checking")
                : checkedAt && t("agentUpdates.checked", { ago: ago(checkedAt) })}
            </span>
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  size="icon-sm"
                  variant="docked"
                  className="aria-disabled:text-text-muted"
                  aria-label={t("agentUpdates.check")}
                  aria-disabled={looking}
                  onClick={() => {
                    if (!looking) {
                      check.mutate();
                    }
                  }}
                >
                  <RotateCw className={cn("size-3.5", looking && "animate-spin")} aria-hidden />
                </Button>
              </TooltipTrigger>
              <TooltipContent side="bottom">{t("agentUpdates.check")}</TooltipContent>
            </Tooltip>
            {ready.length > 1 ? (
              <Button
                size="sm"
                variant="docked"
                className="text-xs"
                disabled={ask.isPending}
                onClick={() => ask.mutate(ready.map((own) => own.kind))}
              >
                {t("agentUpdates.updateMany", { count: ready.length })}
              </Button>
            ) : null}
          </span>
        ) : null
      }
      data-testid="agents-zone"
    >
      {error ? <RequestErrorText error={error} /> : null}
      <HomeFrame data-testid="agents-home-frame">
        <ul>
          {installed.map((own) => (
            <AgentVersionRow
              key={own.kind}
              agent={own}
              standing={standings.find(({ kind }) => kind === own.kind)}
              looking={looking}
              busy={ask.isPending || giveUp.isPending}
              onUpdate={() => ask.mutate([own.kind])}
              onGiveUp={() => giveUp.mutate(own.kind)}
              onCheck={() => check.mutate()}
              onShow={() => setShown(own.kind)}
            />
          ))}
        </ul>
        {installed.length === 0 ? (
          <p className="p-4 text-[13px] text-text-secondary">{t("sessions.noCliText")}</p>
        ) : null}
      </HomeFrame>
      <AgentUpdateOutput
        standing={standings.find(({ kind }) => kind === shown)}
        onClose={() => setShown(null)}
      />
    </HomeZone>
  );
}
