import { Check, Clock3, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { MergeRequestSummary } from "@/domain/mergeRequest/mergeRequest";
import { mergeSteps } from "@/domain/mergeRequest/mergeSteps";

const ICONS = {
  done: <Check className="mt-0.5 size-3.5 shrink-0 text-status-emerald" aria-hidden />,
  waits: <Clock3 className="mt-0.5 size-3.5 shrink-0 text-status-amber" aria-hidden />,
  failed: <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-status-rose" aria-hidden />,
};

type MergeStepsProps = {
  mergeRequest: MergeRequestSummary;
  /** Leaves out what is already done. */
  onlyMissing?: boolean;
};

/** What a merge request needs before it goes in. */
export function MergeSteps({ mergeRequest: own, onlyMissing }: MergeStepsProps) {
  const { t } = useTranslation();
  const steps = mergeSteps(own).filter((step) => !onlyMissing || step.state !== "done");
  const text = (id: (typeof steps)[number]["id"], done: boolean) => {
    if (id === "pipeline") {
      return t(`mergeRequests.step.pipeline.${own.pipeline}`);
    }
    const count = id === "approvals" ? (own.approvals.left ?? 0) : own.openThreads;
    return t(`mergeRequests.step.${id}.${done ? "done" : "missing"}`, {
      count,
      branch: own.targetBranch,
    });
  };
  if (steps.length === 0) {
    return <p className="text-[13px] text-text-secondary">{t("mergeRequests.step.nothing")}</p>;
  }
  return (
    <ul className="space-y-1.5 text-[13px]">
      {steps.map(({ id, state }) => (
        <li key={id} className="flex gap-2">
          {ICONS[state]}
          <span>{text(id, state === "done")}</span>
        </li>
      ))}
    </ul>
  );
}
