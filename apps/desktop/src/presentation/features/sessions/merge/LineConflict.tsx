import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  type ConflictStanding,
  linesOf,
  type MergeAnswer,
  type MergeConflict,
} from "@/domain/agentSession/copyMerge";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";
import { CodeLines } from "@/presentation/features/sessions/merge/CodeLines";
import { ConflictBox } from "@/presentation/features/sessions/merge/ConflictBox";
import { ConflictResult } from "@/presentation/features/sessions/merge/ConflictResult";
import { ConflictSide } from "@/presentation/features/sessions/merge/ConflictSide";
import type { MergeActions } from "@/presentation/features/sessions/merge/mergeActions";

type LineConflictProps = {
  conflict: MergeConflict;
  standing: ConflictStanding;
  /** Its place among the conflicts of the file, from 1, and how many there are. */
  place: number;
  count: number;
  actions: MergeActions;
};

/** Lines that both sides changed: what each one has, what the agent proposes, and what stays. */
export function LineConflict({ conflict, standing, place, count, actions }: LineConflictProps) {
  const { t } = useTranslation();
  const { cliName, working, decide, ask } = actions;
  const { answer, proposal, asked } = standing;
  const [draft, setDraft] = useState<string | null>(null);
  const choose = (own: MergeAnswer | null) => decide(conflict.id, own);
  const around = { above: conflict.above, below: conflict.below, line: conflict.line };
  const proposed = proposal ? linesOf(conflict, { type: "proposed" }, proposal) : null;
  const waits = working && asked && !proposal;

  const body = () => {
    if (draft !== null) {
      const label = t("sessions.merge.writeLabel", { place });
      return (
        <div className="space-y-2">
          <Textarea
            aria-label={label}
            className="font-mono text-[12.5px] leading-[22px] md:text-[12.5px]"
            spellCheck={false}
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
          />
          <div className="flex gap-2">
            <Button
              size="sm"
              onClick={() => {
                choose({ type: "text", text: draft });
                setDraft(null);
              }}
            >
              {t("sessions.merge.useText")}
            </Button>
            <Button size="sm" variant="outline" onClick={() => setDraft(null)}>
              {t("common.cancel")}
            </Button>
          </div>
        </div>
      );
    }
    if (answer) {
      const text = linesOf(conflict, answer, proposal);
      return (
        <ConflictResult
          conflict={conflict}
          text={text}
          origin={t(`sessions.merge.origin.${answer.type}`, { agent: cliName })}
          actions={
            <>
              <Button size="sm" variant="outline" onClick={() => setDraft(text)}>
                {t("sessions.merge.edit")}
              </Button>
              <Button size="sm" variant="outline" onClick={() => choose(null)}>
                {t("sessions.merge.undo")}
              </Button>
            </>
          }
        />
      );
    }
    return (
      <>
        {proposal && proposed !== null ? (
          <>
            {proposal.why ? (
              <p className="text-[13.5px] leading-5 text-text-secondary">
                <span className="font-semibold text-text-primary">{cliName}:</span> {proposal.why}
              </p>
            ) : null}
            <ConflictResult
              conflict={conflict}
              text={proposed}
              origin={t("sessions.merge.proposedBy", { agent: cliName })}
              actions={
                <>
                  <Button size="sm" variant="outline" onClick={() => setDraft(proposed)}>
                    {t("sessions.merge.edit")}
                  </Button>
                  <Button size="sm" onClick={() => choose({ type: "proposed" })}>
                    {t("sessions.merge.accept")}
                  </Button>
                </>
              }
            />
          </>
        ) : null}
        {!proposal && conflict.before ? (
          <details className="text-[13px] text-text-secondary">
            <summary className="w-fit cursor-pointer rounded-sm">
              {t("sessions.merge.before")}
            </summary>
            <pre className="mt-1.5 overflow-x-auto rounded-lg bg-surface-canvas px-3 py-2 font-mono text-[12.5px] leading-[22px]">
              {conflict.before}
            </pre>
          </details>
        ) : null}
        <div className="flex flex-wrap gap-3">
          <ConflictSide
            side="project"
            detail={t("sessions.merge.projectNow")}
            onUse={waits ? undefined : () => choose({ type: "project" })}
          >
            <CodeLines {...around} text={conflict.project} tone="project" />
          </ConflictSide>
          <ConflictSide
            side="conversation"
            detail={cliName}
            onUse={waits ? undefined : () => choose({ type: "conversation" })}
          >
            <CodeLines {...around} text={conflict.conversation} tone="conversation" />
          </ConflictSide>
        </div>
        {waits ? null : (
          <div className="flex flex-wrap items-center gap-2">
            <Button
              size="sm"
              variant="outline"
              title={t("sessions.merge.useBothHint")}
              onClick={() => choose({ type: "both" })}
            >
              {t("sessions.merge.useBoth")}
            </Button>
            <Button size="sm" variant="outline" onClick={() => setDraft(conflict.project)}>
              {t("sessions.merge.write")}
            </Button>
            {proposal ? null : (
              <Button
                size="sm"
                variant="outline"
                disabled={working}
                onClick={() => ask(conflict.id)}
              >
                {t("sessions.merge.ask", { agent: cliName })}
              </Button>
            )}
          </div>
        )}
      </>
    );
  };

  return (
    <ConflictBox
      title={t("sessions.merge.place", { place, count })}
      detail={t("sessions.merge.line", { line: conflict.line })}
      standing={standing}
      working={working}
    >
      {!answer && !proposal && asked && !working ? (
        <p className="text-[13px] text-text-secondary">
          {t("sessions.merge.noProposal", { agent: cliName })}
        </p>
      ) : null}
      {body()}
    </ConflictBox>
  );
}
