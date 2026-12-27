import { ArrowLeftRight, Bell, Check, Clock3 } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { usePlanReminder } from "@/application/useCases/agentRun/usePlanReminder";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { AgentRunSnapshot } from "@/domain/agentRun/agentRun";
import { Button } from "@/presentation/components/ui/button";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { Notice } from "@/presentation/components/ui/notice";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useReached } from "@/presentation/hooks/useReached";

export type GoOn = {
  projectId: string;
  busy: boolean;
  /** Goes on with the work, with this CLI. */
  with: (providerSlug: string) => void;
};

type RunLimitProps = {
  run: AgentRunSnapshot;
  resetsAtUnixMs: number | null;
  cliName: string;
  /** What was done and where it remains. */
  text: string;
  /** Null for a run that is not the last one: there is nothing to go on with. */
  goOn: GoOn | null;
};

/** The plan of the person ran out. Nothing changes the CLI by itself: another account may cost. */
export function RunLimit({ run, resetsAtUnixMs, cliName, text, goOn }: RunLimitProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const back = useReached(resetsAtUnixMs);

  if (back && goOn) {
    return (
      <Notice
        icon={Check}
        tone="next"
        className="mt-2"
        role="status"
        data-testid="run-limit-back"
        title={t("cardJourney.run.limitBackTitle", { cli: cliName })}
        actions={
          <Button size="sm" disabled={goOn.busy} onClick={() => goOn.with(run.providerSlug)}>
            {t("cardJourney.run.limitGoOnNow")}
          </Button>
        }
      >
        {t("cardJourney.run.limitBackText")}
      </Notice>
    );
  }
  return (
    <div className="mt-2 space-y-2.5">
      <Notice
        icon={Clock3}
        tone="you"
        role="status"
        data-testid="run-limit"
        title={t("cardJourney.run.limitTitle", { cli: cliName })}
      >
        {resetsAtUnixMs
          ? t("cardJourney.run.limitResets", { time: formats.dateTime(resetsAtUnixMs) })
          : null}{" "}
        {text}
      </Notice>
      {goOn ? (
        <div className="grid gap-2.5 sm:grid-cols-2">
          {resetsAtUnixMs ? (
            <WaitForPlan run={run} projectId={goOn.projectId} backAtUnixMs={resetsAtUnixMs} />
          ) : null}
          <AnotherAgent run={run} goOn={goOn} />
        </div>
      ) : null}
    </div>
  );
}

const CHOICE =
  "flex flex-col gap-2.5 rounded-xl border border-border-subtle bg-surface-elevated p-3.5";
const TITLE = "flex items-center gap-2 text-sm font-semibold";

function WaitForPlan({
  run,
  projectId,
  backAtUnixMs,
}: {
  run: AgentRunSnapshot;
  projectId: string;
  backAtUnixMs: number;
}) {
  const { t } = useTranslation();
  const formats = useFormats();
  const reminder = usePlanReminder(projectId, run.id);
  const words = { time: formats.dateTime(backAtUnixMs) };
  return (
    <section className={CHOICE} data-testid="run-limit-wait">
      <h3 className={TITLE}>
        <Bell className="size-4 text-accent-brand-bright" aria-hidden />
        {t(reminder.wanted ? "cardJourney.run.limitWaitSet" : "cardJourney.run.limitWait", words)}
      </h3>
      <p className="flex-1 text-[13px] text-text-secondary">
        {t(
          reminder.wanted ? "cardJourney.run.limitWaitSetText" : "cardJourney.run.limitWaitText",
          words,
        )}
      </p>
      <div>
        <Button
          size="sm"
          variant={reminder.wanted ? "ghost" : "default"}
          disabled={reminder.changing}
          onClick={() => reminder.change(!reminder.wanted)}
        >
          {t(reminder.wanted ? "cardJourney.run.limitCancel" : "cardJourney.run.limitTell")}
        </Button>
      </div>
    </section>
  );
}

function AnotherAgent({ run, goOn }: { run: AgentRunSnapshot; goOn: GoOn }) {
  const { t } = useTranslation();
  const known = useDetectedAgents().data?.agents ?? [];
  const others = known.filter((own) => own.installed && own.kind !== run.providerSlug);
  const [picked, setPicked] = useState<string | null>(null);
  const chosen = others.find((own) => own.kind === picked) ?? others[0];
  return (
    <section className={CHOICE} data-testid="run-limit-other">
      <h3 className={TITLE}>
        <ArrowLeftRight className="size-4 text-accent-brand-bright" aria-hidden />
        {t("cardJourney.run.limitOther")}
      </h3>
      <p className="flex-1 text-[13px] text-text-secondary">
        {t(chosen ? "cardJourney.run.limitOtherText" : "cardJourney.run.limitNoOther")}
      </p>
      {chosen ? (
        <div className="flex items-center gap-2">
          <NativeSelect
            size="sm"
            aria-label={t("cardJourney.run.limitOther")}
            value={chosen.kind}
            onChange={(event) => setPicked(event.target.value)}
          >
            {others.map((own) => (
              <NativeSelectOption key={own.kind} value={own.kind}>
                {own.displayName}
              </NativeSelectOption>
            ))}
          </NativeSelect>
          <Button
            size="sm"
            variant="outline"
            disabled={goOn.busy}
            onClick={() => goOn.with(chosen.kind)}
          >
            {t("cardJourney.run.limitGoOn")}
          </Button>
        </div>
      ) : null}
    </section>
  );
}
