import { useTranslation } from "react-i18next";
import type { FileLayerDiff } from "@/domain/board/cardReview";
import { ReviewBox } from "@/presentation/features/card-journey/review/ReviewBox";

/** The files that changed, each with a part of its changes. */
export function ReviewFiles({ files }: { files: FileLayerDiff[] }) {
  const { t } = useTranslation();
  if (files.length === 0) {
    return null;
  }
  return (
    <ReviewBox title={t("cardReview.files.title")} aside={files.length}>
      <ul className="max-h-96 overflow-y-auto">
        {files.map((file) => (
          <li key={file.path} className="border-t border-border-hairline">
            <details>
              <summary className="flex cursor-pointer items-center gap-2 px-3.5 py-2 text-[12.5px]">
                <span className="min-w-0 flex-1 truncate font-mono" title={file.path}>
                  {file.path}
                </span>
                <span className="shrink-0 tabular-nums">
                  <span className="text-status-emerald">+{file.additions}</span>{" "}
                  <span className="text-status-rose">−{file.deletions}</span>
                </span>
              </summary>
              <pre className="max-h-60 overflow-auto bg-surface-canvas px-3.5 py-2 font-mono text-[11.5px] text-text-secondary">
                {file.diffExcerpt || t("cardReview.diffs.emptyExcerpt")}
              </pre>
            </details>
          </li>
        ))}
      </ul>
    </ReviewBox>
  );
}
