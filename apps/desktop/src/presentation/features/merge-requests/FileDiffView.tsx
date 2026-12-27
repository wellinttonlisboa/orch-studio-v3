import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { FileDiff, HunkLine, ReviewThread } from "@/domain/mergeRequest/mergeRequestCode";
import { threadsInFile } from "@/domain/mergeRequest/threadsInFile";
import { DiffLines } from "@/presentation/components/agent-run/DiffLines";
import { LineCounts } from "@/presentation/components/agent-run/LineCounts";
import { ReviewThreadView } from "@/presentation/features/merge-requests/ReviewThreadView";
import type { AskAgent } from "@/presentation/features/merge-requests/useAskAgent";

type FileDiffViewProps = { file: FileDiff; threads: ReviewThread[]; agent: AskAgent | null };

const numbered = (lines: HunkLine[]) =>
  lines.map(({ kind, text, oldNumber, newNumber }) => ({
    kind,
    text,
    number: newNumber ?? oldNumber,
  }));

/** What changed in a file, with each conversation under the line that it is about. */
export function FileDiffView({ file, threads, agent }: FileDiffViewProps) {
  const { t } = useTranslation();
  const { hunks, outside } = useMemo(() => threadsInFile(file, threads), [file, threads]);
  return (
    <section className="space-y-2.5" data-testid="merge-request-file">
      <header className="flex flex-wrap items-center gap-3">
        <h2 className="min-w-0 flex-1 font-mono text-[13px] break-all">
          {file.previousPath ? `${file.previousPath} → ` : null}
          {file.path}
        </h2>
        <LineCounts added={file.added} removed={file.removed} />
      </header>
      {hunks.length === 0 ? (
        <p className="text-sm text-text-secondary">
          {t(file.leftOut ? "mergeRequests.code.tooLarge" : "mergeRequests.code.noLines")}
        </p>
      ) : null}
      {hunks.flatMap((parts, hunk) =>
        parts.map((part, position) => (
          <div
            // biome-ignore lint/suspicious/noArrayIndexKey: the parts of a change do not move
            key={`${hunk}-${position}`}
            className="space-y-2"
          >
            <DiffLines lines={numbered(part.lines)} />
            {part.threads.length > 0 ? (
              <div className="space-y-2 pl-6 sm:pl-12">
                {part.threads.map((own) => (
                  <ReviewThreadView key={own.id} thread={own} agent={agent} />
                ))}
              </div>
            ) : null}
          </div>
        )),
      )}
      {outside.length > 0 ? (
        <div className="space-y-2">
          <h3 className="text-[13px] font-semibold">{t("mergeRequests.code.outside")}</h3>
          {outside.map((own) => (
            <ReviewThreadView key={own.id} thread={own} agent={agent} showPlace />
          ))}
        </div>
      ) : null}
    </section>
  );
}
