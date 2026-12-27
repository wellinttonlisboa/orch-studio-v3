import { useTranslation } from "react-i18next";
import type { FileChange } from "@/domain/board/agentRun";
import { DiffLines } from "@/presentation/features/card-journey/run/DiffLines";
import { LineCounts } from "@/presentation/features/card-journey/run/LineCounts";

type FileChangesProps = {
  files: FileChange[];
  /** Whether to name a file that is alone too. */
  named?: boolean;
};

/** The lines of each file of a change. */
export function FileChanges({ files, named = false }: FileChangesProps) {
  const { t } = useTranslation();
  return files.map((file) => (
    <div key={file.path} className="space-y-1.5">
      {named || files.length > 1 ? (
        <div className="flex items-center gap-2 font-mono text-xs text-text-secondary">
          <span className="truncate">{file.path}</span>
          <LineCounts added={file.added} removed={file.removed} />
        </div>
      ) : null}
      {file.lines.length > 0 ? (
        <DiffLines lines={file.lines} className="max-h-80" />
      ) : (
        <p className="text-xs text-text-muted">{t("cardJourney.run.noDiff")}</p>
      )}
    </div>
  ));
}
