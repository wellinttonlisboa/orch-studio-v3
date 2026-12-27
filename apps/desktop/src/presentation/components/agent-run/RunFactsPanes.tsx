import { useTranslation } from "react-i18next";
import type { AgentRunOutput } from "@/domain/agentRun/agentRun";
import { UsagePane } from "@/presentation/components/agent-run/UsagePane";
import { type Fact, Facts } from "@/presentation/components/ui/facts";
import { Pane } from "@/presentation/components/ui/pane";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Who worked in the run and what it used. */
export function RunFactsPanes({ output, cliName }: { output: AgentRunOutput; cliName: string }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { run } = output;
  const running = run.status === "running";
  const facts: Fact[] = [
    ...(run.stage
      ? [{ label: t("cardJourney.pane.stage"), value: t(`cardStage.${run.stage}`) }]
      : []),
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
      <UsagePane
        title={t(running ? "cardJourney.pane.usageSoFar" : "cardJourney.pane.usage")}
        usage={output.usage}
        running={running}
        cliName={cliName}
      />
    </>
  );
}
