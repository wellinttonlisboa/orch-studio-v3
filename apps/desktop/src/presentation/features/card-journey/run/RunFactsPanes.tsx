import { useTranslation } from "react-i18next";
import type { AgentRunOutput, AgentUsage } from "@/domain/board/agentRun";
import { type Fact, Facts } from "@/presentation/components/ui/facts";
import { Pane } from "@/presentation/components/ui/pane";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Who worked in the run and what it used. */
export function RunFactsPanes({ output, cliName }: { output: AgentRunOutput; cliName: string }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { run } = output;
  const facts: Fact[] = [
    { label: t("cardJourney.pane.stage"), value: t(`cardStage.${run.stage}`) },
    { label: t("cardJourney.pane.cli"), value: cliName },
    ...(output.model ? [{ label: t("cardJourney.pane.model"), value: output.model }] : []),
    { label: t("cardJourney.pane.started"), value: formats.dateTime(run.startedAtUnixMs) },
    ...(run.finishedAtUnixMs
      ? [
          {
            label: t("cardJourney.pane.took"),
            value: formats.duration(run.finishedAtUnixMs - run.startedAtUnixMs),
          },
        ]
      : []),
  ];
  return (
    <>
      <Pane title={t("cardJourney.pane.agent")}>
        <Facts facts={facts} />
      </Pane>
      <UsagePane usage={output.usage} running={run.status === "running"} cliName={cliName} />
    </>
  );
}

function UsagePane({
  usage,
  running,
  cliName,
}: {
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
      title={t(running ? "cardJourney.pane.usageSoFar" : "cardJourney.pane.usage")}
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
