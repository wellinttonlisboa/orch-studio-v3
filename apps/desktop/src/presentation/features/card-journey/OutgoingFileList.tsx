import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardChange } from "@/application/useCases/mergeRequest/useCardChange";
import type { OutgoingFile } from "@/domain/mergeRequest/cardChanges";
import { DiffLines } from "@/presentation/components/agent-run/DiffLines";
import { LineCounts } from "@/presentation/components/agent-run/LineCounts";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Badge } from "@/presentation/components/ui/badge";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import type { FileChoice } from "@/presentation/features/card-journey/useFileChoice";
import { cn } from "@/presentation/lib/cn";

const MARKS = {
  added: { letter: "A", tone: "text-status-emerald" },
  modified: { letter: "M", tone: "text-status-blue" },
  deleted: { letter: "D", tone: "text-status-rose" },
} as const;

type OutgoingFileListProps = {
  projectId: string;
  cardId: string;
  files: OutgoingFile[];
  choice: FileChoice;
};

/** The files that may go in the commit. Each one opens to show what changed. */
export function OutgoingFileList({ projectId, cardId, files, choice }: OutgoingFileListProps) {
  const { t } = useTranslation();
  const id = useId();
  const [open, setOpen] = useState<string | null>(null);
  const { picked, pick } = choice;
  const all = picked.length === files.length;
  return (
    <div
      className="overflow-hidden rounded-[10px] border border-border-hairline"
      data-testid="outgoing-files"
    >
      <div className="flex items-center gap-2.5 border-b border-border-hairline bg-surface-docked px-3 py-2 text-[13px] text-text-secondary">
        <Checkbox
          id={`${id}-all`}
          checked={all ? true : picked.length > 0 ? "indeterminate" : false}
          onCheckedChange={() =>
            pick(
              files.map((own) => own.path),
              !all,
            )
          }
        />
        <label htmlFor={`${id}-all`}>
          {t("mergeRequests.files.picked", { count: picked.length, total: files.length })}
        </label>
      </div>
      <ul className="max-h-[32vh] divide-y divide-border-hairline overflow-y-auto">
        {files.map((file) => {
          const { letter, tone } = MARKS[file.kind];
          return (
            <li key={file.path}>
              <div className="flex min-h-8 items-center gap-2.5 px-3 text-[13px]">
                <Checkbox
                  checked={picked.includes(file.path)}
                  onCheckedChange={(on) => pick([file.path], on === true)}
                  aria-label={file.path}
                />
                <abbr
                  className={cn("w-3 shrink-0 font-mono text-xs no-underline", tone)}
                  title={t(`mergeRequests.files.${file.kind}`)}
                >
                  {letter}
                </abbr>
                <button
                  type="button"
                  className="min-w-0 flex-1 truncate rounded text-left font-mono text-xs outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
                  title={file.path}
                  aria-expanded={open === file.path}
                  onClick={() => setOpen(open === file.path ? null : file.path)}
                >
                  {file.path}
                </button>
                {file.mayHaveSecret ? (
                  <Badge variant="warning">{t("mergeRequests.files.secret")}</Badge>
                ) : null}
                <LineCounts added={file.added} removed={file.removed} />
              </div>
              {open === file.path ? (
                <OutgoingFileLines projectId={projectId} cardId={cardId} path={file.path} />
              ) : null}
            </li>
          );
        })}
      </ul>
    </div>
  );
}

type OutgoingFileLinesProps = { projectId: string; cardId: string; path: string };

function OutgoingFileLines({ projectId, cardId, path }: OutgoingFileLinesProps) {
  const { t } = useTranslation();
  const { data: file, error } = useCardChange(projectId, cardId, path);
  if (!file || file.hunks.length === 0) {
    return (
      <p className="px-3 pb-2.5 text-[13px] text-text-secondary" role="status">
        {error ? (
          <RequestErrorText error={error} />
        ) : (
          t(file ? "mergeRequests.files.noLines" : "state.loading")
        )}
      </p>
    );
  }
  return (
    <div className="space-y-2 px-3 pb-3">
      {file.hunks.map((lines, position) => (
        <DiffLines
          // biome-ignore lint/suspicious/noArrayIndexKey: the parts of a change do not move
          key={position}
          lines={lines.map(({ kind, text, oldNumber, newNumber }) => ({
            kind,
            text,
            number: newNumber ?? oldNumber,
          }))}
        />
      ))}
    </div>
  );
}
