import { useTranslation } from "react-i18next";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { AgentCapabilities } from "@/domain/agent/capabilities";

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
    return <p className="text-sm text-red-500">{t("state.error")}</p>;
  }

  return (
    <section className="space-y-4">
      <header>
        <h2 className="text-lg font-semibold">{t("agents.section.title")}</h2>
        <p className="text-sm text-[var(--color-text-secondary)]">{t("agents.section.subtitle")}</p>
      </header>
      <ul className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
        {query.data?.map((agent) => (
          <li
            key={agent.kind}
            className="rounded-lg border border-[var(--color-border-subtle)] bg-[var(--color-surface-0)] p-4 shadow-sm"
          >
            <div className="flex items-start justify-between gap-2">
              <div>
                <h3 className="font-medium">{agent.displayName}</h3>
                <p className="text-xs text-[var(--color-text-secondary)]">{agent.kind}</p>
              </div>
              <span
                className={`rounded-full px-2 py-0.5 text-[10px] font-medium uppercase tracking-wide ${
                  agent.installed
                    ? "bg-emerald-500/15 text-emerald-600 dark:text-emerald-300"
                    : "bg-[var(--color-surface-3)] text-[var(--color-text-secondary)]"
                }`}
              >
                {agent.installed ? t("agents.installed") : t("agents.not_installed")}
              </span>
            </div>
            {agent.version ? (
              <p className="mt-2 text-xs text-[var(--color-text-secondary)]">{agent.version}</p>
            ) : null}
            <div className="mt-3">
              <p className="mb-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--color-text-secondary)]">
                {t("agents.capabilities.title")}
              </p>
              <div className="flex flex-wrap gap-1">
                {activeCapabilityLabels(agent.capabilities).map((key) => (
                  <span
                    key={key}
                    className="rounded border border-[var(--color-border-subtle)] bg-[var(--color-accent-muted)] px-1.5 py-0.5 text-[10px] text-[var(--color-text-primary)]"
                  >
                    {t(key)}
                  </span>
                ))}
              </div>
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}
