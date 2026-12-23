import { useTranslation } from "react-i18next";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { AgentCapabilities } from "@/domain/agent/capabilities";
import { Badge } from "@/presentation/components/ui/badge";
import { CardContent, CardHeader, CardTitle } from "@/presentation/components/ui/card";
import { SurfaceCard } from "@/presentation/components/ui/surface-card";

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

export function AgentsPanel() {
  const { t } = useTranslation();
  const query = useDetectedAgents();

  if (query.isLoading) {
    return <p className="text-sm text-[var(--color-text-secondary)]">{t("state.loading")}</p>;
  }

  if (query.isError) {
    return <p className="text-sm text-[var(--color-destructive)]">{t("state.error")}</p>;
  }

  return (
    <section className="space-y-4">
      <header>
        <h2 className="text-lg font-semibold">{t("agents.section.title")}</h2>
        <p className="text-sm text-[var(--color-text-secondary)]">{t("agents.section.subtitle")}</p>
      </header>
      <ul className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
        {query.data?.map((agent) => (
          <li key={agent.kind}>
            <SurfaceCard variant="outline">
              <CardHeader className="flex flex-row items-start justify-between gap-2 space-y-0">
                <div>
                  <CardTitle className="text-base">{agent.displayName}</CardTitle>
                  <p className="text-xs text-[var(--color-text-secondary)]">{agent.kind}</p>
                </div>
                <Badge
                  variant={agent.installed ? "default" : "secondary"}
                  className={agent.installed ? undefined : "opacity-80"}
                >
                  {agent.installed ? t("agents.installed") : t("agents.not_installed")}
                </Badge>
              </CardHeader>
              <CardContent className="space-y-3">
                {agent.version ? (
                  <p className="text-xs text-[var(--color-text-secondary)]">{agent.version}</p>
                ) : null}
                <div>
                  <p className="mb-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--color-text-secondary)]">
                    {t("agents.capabilities.title")}
                  </p>
                  <div className="flex flex-wrap gap-1">
                    {activeCapabilityLabels(agent.capabilities).map((key) => (
                      <Badge key={key} variant="default" className="normal-case">
                        {t(key)}
                      </Badge>
                    ))}
                  </div>
                </div>
              </CardContent>
            </SurfaceCard>
          </li>
        ))}
      </ul>
    </section>
  );
}
