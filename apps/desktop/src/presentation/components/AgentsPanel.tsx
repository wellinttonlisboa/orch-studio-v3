import { useMutation } from "@tanstack/react-query";
import { Loader2, RefreshCw, Wand2 } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useDetectedAgents, useRescanAgents } from "@/application/useCases/useDetectedAgents";
import { useSyncAgentRules } from "@/application/useCases/useSyncAgentRules";
import type { AgentCapabilities } from "@/domain/agent/capabilities";
import type { AgentCapabilityProfile } from "@/domain/agent/capabilityProfile";
import type { RuleSyncReport } from "@/domain/agent/ruleSyncReport";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";
import { useUiStore } from "@/stores/uiStore";

const capabilityKeys = [
  "hooks",
  "tokenStream",
  "terminal",
  "ruleSync",
  "mcp",
  "headless",
  "images",
] as const satisfies readonly (keyof AgentCapabilities)[];

const capabilityI18nKey: Record<(typeof capabilityKeys)[number], string> = {
  hooks: "agents.capability.hooks",
  tokenStream: "agents.capability.token_stream",
  terminal: "agents.capability.terminal",
  ruleSync: "agents.capability.rule_sync",
  mcp: "agents.capability.mcp",
  headless: "agents.capability.headless",
  images: "agents.capability.images",
};

const providerAccent: Record<string, string> = {
  claude_code: "border-l-violet-500",
  codex_cli: "border-l-emerald-500",
  cursor_cli: "border-l-sky-500",
  opencode: "border-l-orange-500",
  gemini_cli: "border-l-amber-500",
  kiro: "border-l-rose-500",
  generic: "border-l-slate-500",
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

function SyncRulesSummary({ report }: { report: RuleSyncReport }) {
  const { t } = useTranslation();
  return (
    <div className="rounded-md border border-border-hairline bg-surface-2/80 p-3 text-xs">
      <p className="font-medium text-text-primary">{t("agents.syncRules.summaryTitle")}</p>
      <ul className="mt-2 space-y-2">
        {report.entries.map((entry) => (
          <li key={entry.kind}>
            <span className="font-mono text-[10px] uppercase text-text-secondary">
              {entry.kind}
            </span>
            {entry.written.map((file) => (
              <p key={`w-${file.relativePath}`} className="text-emerald-600 dark:text-emerald-400">
                {t("agents.syncRules.wrote", { path: file.relativePath })}
              </p>
            ))}
            {entry.unchanged.map((file) => (
              <p key={`u-${file.relativePath}`} className="text-text-secondary">
                {t("agents.syncRules.unchanged", { path: file.relativePath })}
              </p>
            ))}
            {entry.errors.map((error) => (
              <p key={error} className="text-destructive">
                {error}
              </p>
            ))}
          </li>
        ))}
      </ul>
    </div>
  );
}

export function AgentsPanel() {
  const { t, i18n } = useTranslation();
  const query = useDetectedAgents();
  const rescan = useRescanAgents();
  const syncRules = useSyncAgentRules();
  const { agent } = useGateways();
  const installHooks = useMutation({
    mutationFn: (projectId: string) => agent.installAgentHooks(projectId),
  });
  const removeHooks = useMutation({
    mutationFn: (projectId: string) => agent.removeAgentHooks(projectId),
  });
  const activeProjectId = useUiStore((s) => s.activeProjectId);
  const [lastSync, setLastSync] = useState<RuleSyncReport | null>(null);

  const snapshot = query.data;
  const agents = snapshot?.agents ?? [];
  const hooksCapable = agents.some((item) => item.capabilityProfile.capabilities.hooks);

  if (query.isLoading && !snapshot) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  if (query.isError && !snapshot) {
    return <p className="text-sm text-destructive">{t("agents.rescan.error")}</p>;
  }

  const backgroundRefreshFailed = query.isError && snapshot !== undefined;
  const rescanFailed = rescan.isError;
  const syncFailed = syncRules.isError;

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
        <div className="flex flex-wrap gap-2">
          {activeProjectId && hooksCapable ? (
            <>
              <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={installHooks.isPending}
                onClick={() => installHooks.mutate(activeProjectId)}
              >
                {t("agents.hooks.install")}
              </Button>
              <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={removeHooks.isPending}
                onClick={() => removeHooks.mutate(activeProjectId)}
              >
                {t("agents.hooks.remove")}
              </Button>
            </>
          ) : null}
          {activeProjectId ? (
            <Button
              type="button"
              variant="default"
              size="sm"
              disabled={syncRules.isPending}
              onClick={() =>
                syncRules.mutate(
                  { projectId: activeProjectId },
                  { onSuccess: (report) => setLastSync(report) },
                )
              }
            >
              {syncRules.isPending ? (
                <Loader2 className="size-4 animate-spin" aria-hidden />
              ) : (
                <Wand2 className="size-4" aria-hidden />
              )}
              {t("agents.syncRules.action")}
            </Button>
          ) : null}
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
        </div>
      </header>
      {!activeProjectId ? (
        <p className="text-sm text-text-secondary">{t("agents.syncRules.noProject")}</p>
      ) : null}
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
      {syncFailed ? (
        <p className="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">
          {t("agents.syncRules.error")}
        </p>
      ) : null}
      {lastSync ? <SyncRulesSummary report={lastSync} /> : null}
      <ul className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
        {agents.map((agent) => (
          <li key={agent.kind}>
            <Card
              className={cn(
                "border-border bg-card/80 shadow-xs border-l-4",
                providerAccent[agent.kind] ?? providerAccent.generic,
              )}
            >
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
