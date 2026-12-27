import { useTranslation } from "react-i18next";
import type { AgentUsage } from "@/domain/agentRun/agentRun";
import { Facts } from "@/presentation/components/ui/facts";
import { Pane } from "@/presentation/components/ui/pane";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Tokens and cost, saying what the CLI did not tell. */
export function UsagePane({
  title,
  usage,
  running,
  cliName,
}: {
  title: string;
  usage: AgentUsage;
  running: boolean;
  cliName: string;
}) {
  const { t } = useTranslation();
  const formats = useFormats();
  const told = (value: number | null, format: (value: number) => string) =>
    value === null ? (
      <span className="text-text-muted">{t("cardJourney.usage.notTold")}</span>
    ) : (
      format(value)
    );
  return (
    <Pane
      title={title}
      aside={running ? null : t(`cardJourney.usage.${usage.coverage}`)}
      data-testid="run-usage"
    >
      {usage.coverage === "unavailable" ? (
        <p className="text-[13px] text-text-secondary">
          {t(running ? "cardJourney.usage.waiting" : "cardJourney.usage.none", { cli: cliName })}
        </p>
      ) : (
        <Facts
          facts={[
            {
              label: t("cardJourney.usage.input"),
              value: told(usage.inputTokens, formats.number),
            },
            {
              label: t("cardJourney.usage.cached"),
              value: told(usage.cachedInputTokens, formats.number),
            },
            {
              label: t("cardJourney.usage.output"),
              value: told(usage.outputTokens, formats.number),
            },
            ...(usage.reasoningTokens
              ? [
                  {
                    label: t("cardJourney.usage.reasoning"),
                    value: formats.number(usage.reasoningTokens),
                  },
                ]
              : []),
            { label: t("cardJourney.usage.cost"), value: told(usage.costUsd, formats.usd) },
          ]}
        />
      )}
    </Pane>
  );
}
