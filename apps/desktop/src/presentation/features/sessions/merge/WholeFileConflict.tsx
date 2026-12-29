import { useTranslation } from "react-i18next";
import type { ConflictStanding, WholeConflict } from "@/domain/agentSession/copyMerge";
import { Button } from "@/presentation/components/ui/button";
import { ConflictBox } from "@/presentation/features/sessions/merge/ConflictBox";
import { ConflictSide } from "@/presentation/features/sessions/merge/ConflictSide";
import type { MergeActions } from "@/presentation/features/sessions/merge/mergeActions";
import { useFormats } from "@/presentation/hooks/useFormats";

type WholeFileConflictProps = {
  conflict: WholeConflict;
  standing: ConflictStanding;
  actions: MergeActions;
};

/** A file that one side deleted, or that is not text: one of the two stays. */
export function WholeFileConflict({ conflict, standing, actions }: WholeFileConflictProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { cliName, working, decide, ask } = actions;
  const { projectBytes, conversationBytes } = conflict;
  const deletedIn =
    projectBytes === null ? "project" : conversationBytes === null ? "conversation" : null;
  const size = (bytes: number | null) =>
    bytes === null ? t("sessions.merge.deletedHere") : formats.size(bytes);
  const { answer, proposal, asked } = standing;
  const picked = answer?.type === "proposed" ? proposal?.answer.type : answer?.type;
  const suggested = proposal?.answer.type;
  const nameOf = (side: string | undefined) =>
    t(side === "project" ? "sessions.merge.inProject" : "sessions.merge.inConversation");

  return (
    <ConflictBox title={t("sessions.merge.wholeFile")} standing={standing} working={working}>
      <p className="text-[13px] text-text-secondary">
        {t(deletedIn ? `sessions.merge.deletedIn.${deletedIn}` : "sessions.merge.notText")}
      </p>
      {answer ? (
        <div className="flex flex-wrap items-center gap-3 text-sm">
          <p className="min-w-0 flex-1">{t("sessions.merge.stays", { side: nameOf(picked) })}</p>
          <Button size="sm" variant="outline" onClick={() => decide(conflict.id, null)}>
            {t("sessions.merge.undo")}
          </Button>
        </div>
      ) : (
        <>
          {proposal ? (
            <div className="flex flex-wrap items-center gap-3 text-[13.5px]">
              <p className="min-w-0 flex-1 text-text-secondary">
                <span className="font-semibold text-text-primary">
                  {cliName}: {t("sessions.merge.stays", { side: nameOf(suggested) })}
                </span>{" "}
                {proposal.why}
              </p>
              <Button size="sm" onClick={() => decide(conflict.id, { type: "proposed" })}>
                {t("sessions.merge.accept")}
              </Button>
            </div>
          ) : null}
          <div className="flex flex-wrap gap-3">
            <ConflictSide
              side="project"
              detail={size(projectBytes)}
              onUse={() => decide(conflict.id, { type: "project" })}
            />
            <ConflictSide
              side="conversation"
              detail={size(conversationBytes)}
              onUse={() => decide(conflict.id, { type: "conversation" })}
            />
          </div>
          {deletedIn && !proposal && !(working && asked) ? (
            <Button
              size="sm"
              variant="outline"
              className="self-start"
              disabled={working}
              onClick={() => ask(conflict.id)}
            >
              {t("sessions.merge.ask", { agent: cliName })}
            </Button>
          ) : null}
        </>
      )}
    </ConflictBox>
  );
}
