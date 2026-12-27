import { CircleX } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { MergeRequest } from "@/domain/mergeRequest/mergeRequest";
import { Notice } from "@/presentation/components/ui/notice";
import { AskAboutPipelineButton } from "@/presentation/features/merge-requests/AskAboutPipelineButton";
import type { AskAgent } from "@/presentation/features/merge-requests/useAskAgent";

type FailedPipelineProps = { mergeRequest: MergeRequest; agent: AskAgent | null };

/** What stopped the pipeline, and who can solve it. Nothing for one that did not fail. */
export function FailedPipeline({ mergeRequest, agent }: FailedPipelineProps) {
  const { t } = useTranslation();
  const { pipeline, failedJobs, state } = mergeRequest;
  if (pipeline !== "failed" || state !== "open" || failedJobs.length === 0) {
    return null;
  }
  return (
    <Notice
      icon={CircleX}
      tone="error"
      title={t("mergeRequests.failed.title")}
      actions={agent ? <AskAboutPipelineButton agent={agent} /> : null}
    >
      {t("mergeRequests.failed.jobs", { count: failedJobs.length, jobs: failedJobs.join(", ") })}
    </Notice>
  );
}
