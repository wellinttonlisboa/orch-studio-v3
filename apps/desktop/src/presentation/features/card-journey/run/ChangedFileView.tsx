import { useTranslation } from "react-i18next";
import type { ChangedFile } from "@/domain/board/agentRunTimeline";
import { DiffLines } from "@/presentation/features/card-journey/run/DiffLines";
import { LineCounts } from "@/presentation/features/card-journey/run/LineCounts";

/** Each change of the run in one file. */
export function ChangedFileView({ file }: { file: ChangedFile }) {
  const { t } = useTranslation();
  return (
    <section className="space-y-3" data-testid="run-file-diff">
      <header className="flex items-center gap-3">
        <h2 className="min-w-0 truncate font-mono text-[13px]">{file.path}</h2>
        <LineCounts added={file.added} removed={file.removed} />
      </header>
      {file.changes.length === 0 ? (
        <p className="text-sm text-text-secondary">{t("cardJourney.run.noDiff")}</p>
      ) : (
        // biome-ignore lint/suspicious/noArrayIndexKey: changes are only added at the end
        file.changes.map((lines, place) => <DiffLines key={place} lines={lines} />)
      )}
    </section>
  );
}
