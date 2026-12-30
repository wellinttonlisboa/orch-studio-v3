import type { TFunction } from "i18next";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";

const STAGE: Record<string, string> = {
  specify: "home.stage.refinement",
  plan: "home.stage.planning",
  tasks: "home.stage.implementing",
  implement: "home.stage.implementing",
  review: "home.stage.testing",
  release: "home.stage.review",
};

/** The second line of a run: what it is, where it stands, and where it works. */
export function runLine(work: WorkingAgent, t: TFunction): string {
  if (!work.run.cardId) {
    return [
      t("home.chat"),
      work.doing ? t(`home.doing.${work.doing}`) : null,
      work.inProjectFolder ? t("home.inProjectFolder") : t("home.readOnly"),
    ]
      .filter(Boolean)
      .join(" · ");
  }
  const stage = work.run.stage ? t(STAGE[work.run.stage] ?? `cardStage.${work.run.stage}`) : null;
  return [
    t("home.card"),
    stage,
    work.inProjectFolder ? t("home.inProjectFolder") : t("home.isolatedWorktree"),
  ]
    .filter(Boolean)
    .join(" · ");
}
