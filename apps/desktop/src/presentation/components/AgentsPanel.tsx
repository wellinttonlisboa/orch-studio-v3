import { Loader2, RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useDetectedAgents, useRescanAgents } from "@/application/useCases/useDetectedAgents";
import type { AgentCapabilities } from "@/domain/agent/capabilities";
import type { AgentCapabilityProfile } from "@/domain/agent/capabilityProfile";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/presentation/components/ui/card";

const capabilityKeys = [
  "hooks",
  "tokenStream",
  "terminal",
  "ruleSync",
  "mcp",
  "headless",
] as const satisfies readonly (keyof AgentCapabilities)[];

const capabilityI18nKey: Record<(typeof capabilityKeys)[number], string> = {
  hooks: "agents.capability.hooks",
  tokenStream: "agents.capability.token_stream",
  terminal: "agents.capability.terminal",
  ruleSync: "agents.capability.rule_sync",
  mcp: "agents.capability.mcp",
  headless: "agents.capability.headless",
};

function activeCapabilityLabels(caps: AgentCapabilities): string[] {
  return capabilityKeys.filter((key) => caps[key]).map((key) => capabilityI18nKey[key]);
}

function capabilitySourceLabel(profile: AgentCapabilityProfile): string {
  return profile.source === "probed"
    ? "agents.capability.source.probed"
    : "agents.capability.source.fallback";
}

function formatDetectedAt(iso: string, locale: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) {
    return iso;
  }
  return new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(date);
}

export function AgentsPanel() {
  const { t, i18n } = useTranslation();
  const query = useDetectedAgents();
  const rescan = useRescanAgents();

  const snapshot = query.data;
  const agents = snapshot?.agents ?? [];

  if (query.isLoading && !snapshot) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  if (query.isError && !snapshot) {
    return <p className="text-sm text-destructive">{t("agents.rescan.error")}</p>;
  }

  const backgroundRefreshFailed = query.isError && snapshot !== undefined;
  const rescanFailed = rescan.isError;

  return (
    <section className="space-y-4">
      <header className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
        <div>
          <h2 className="text-lg font-semibold">{t("agents.section.title")}</h2>
          <p className="text-sm text-text-secondary">{t("agents.section.subtitle")}</p>
          {snapshot?.detectedAt ? (
            <p className="mt-1 text-xs text-text-secondary">
              {t("agents.last_checked", {
                time: formatDetectedAt(snapshot.detectedAt, i18n.language),
              })}
            </p>
          ) : null}
        </div>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={rescan.isPending}
          onClick={() => rescan.mutate()}
        >
          {rescan.isPending ? (
            <Loader2 className="size-4 animate-spin" aria-hidden />
          ) : (
            <RefreshCw className="size-4" aria-hidden />
          )}
          {t("agents.rescan")}
        </Button>
      </header>
      {backgroundRefreshFailed ? (
        <p className="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">
          {t("agents.refresh.failed_banner")}
        </p>
      ) : null}
      {rescanFailed ? (
        <p className="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">
          {t("agents.rescan.error")}
        </p>
      ) : null}
      <ul className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
        {agents.map((agent) => (
          <li key={agent.kind}>
            <Card className="border-border bg-card/80 shadow-xs">
              <CardHeader className="flex flex-row items-start justify-between gap-2 space-y-0">
                <div>
                  <CardTitle className="text-base">{agent.displayName}</CardTitle>
                  <p className="text-xs text-text-secondary">{agent.kind}</p>
                </div>
                <Badge
                  variant={agent.installed ? "default" : "secondary"}
                  className={agent.installed ? undefined : "opacity-80"}
                >
                  {agent.installed ? t("agents.installed") : t("agents.not_installed")}
                </Badge>
              </CardHeader>
              <CardContent className="space-y-3">
                {agent.executablePath ? (
                  <p className="break-all font-mono text-[10px] text-text-secondary">
                    {agent.executablePath}
                  </p>
                ) : null}
                {agent.version ? (
                  <p className="text-xs text-text-secondary">{agent.version}</p>
                ) : null}
                <div>
                  <div className="mb-1 flex flex-wrap items-center gap-2">
                    <p className="text-[10px] font-semibold uppercase tracking-wider text-text-secondary">
                      {t("agents.capabilities.title")}
                    </p>
                    <Badge variant="secondary" className="text-[10px] normal-case">
                      {t(capabilitySourceLabel(agent.capabilityProfile))}
                    </Badge>
                  </div>
                  <div className="flex flex-wrap gap-1">
                    {activeCapabilityLabels(agent.capabilityProfile.capabilities).map((key) => (
                      <Badge key={key} variant="default" className="normal-case">
                        {t(key)}
                      </Badge>
                    ))}
                  </div>
                </div>
              </CardContent>
            </Card>
          </li>
        ))}
      </ul>
    </section>
  );
}
