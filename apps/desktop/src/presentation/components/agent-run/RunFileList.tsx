import { FileText } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ChangedFile } from "@/domain/agentRun/agentRunTimeline";
import { cn } from "@/presentation/lib/cn";

const MARK = {
  created: { letter: "A", color: "text-status-emerald" },
  modified: { letter: "M", color: "text-status-amber" },
  deleted: { letter: "D", color: "text-status-rose" },
} as const;

type RunFileListProps = {
  files: ChangedFile[];
  openPath: string | null;
  onOpen: (path: string) => void;
};

/** Files that changed, by name. */
export function RunFileList({ files, openPath, onOpen }: RunFileListProps) {
  const { t } = useTranslation();
  return (
    <ul className="-mx-1.5" data-testid="run-files">
      {files.map((file) => {
        const mark = MARK[file.kind];
        return (
          <li key={file.path}>
            <button
              type="button"
              title={file.path}
              aria-current={file.path === openPath ? "true" : undefined}
              className={cn(
                "flex h-[26px] w-full items-center gap-1.5 rounded-md px-1.5 text-left text-[12.5px] text-text-secondary hover:bg-surface-interactive/60",
                file.path === openPath && "bg-surface-interactive text-text-primary",
              )}
              onClick={() => onOpen(file.path)}
            >
              <FileText className="size-[13px] shrink-0 text-text-muted" aria-hidden />
              <span className="min-w-0 flex-1 truncate">{file.path.split("/").at(-1)}</span>
              {file.added === null && file.removed === null ? null : (
                <span className="shrink-0 font-mono text-[11px] text-text-muted">
                  +{file.added ?? 0} −{file.removed ?? 0}
                </span>
              )}
              <span className={cn("w-2.5 text-center text-[11.5px] font-bold", mark.color)}>
                <span aria-hidden>{mark.letter}</span>
                <span className="sr-only">{t(`cardJourney.run.file.${file.kind}`)}</span>
              </span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}
