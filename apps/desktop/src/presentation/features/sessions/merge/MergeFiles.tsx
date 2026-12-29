import { Check, FileText } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { asChangedFile } from "@/domain/agentRun/agentRunTimeline";
import { type CopyMerge, decidedOf } from "@/domain/agentSession/copyMerge";
import { ChangedFileView } from "@/presentation/components/agent-run/ChangedFileView";
import { RunFileList } from "@/presentation/components/agent-run/RunFileList";
import { Badge } from "@/presentation/components/ui/badge";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Pane } from "@/presentation/components/ui/pane";
import { cn } from "@/presentation/lib/cn";

type MergeFilesProps = {
  merge: CopyMerge;
  openPath: string | null;
  onOpen: (path: string) => void;
};

/** Files that wait for the person, and the ones that come by themselves. */
export function MergeFiles({ merge, openPath, onOpen }: MergeFilesProps) {
  const { t } = useTranslation();
  const [seen, setSeen] = useState<string | null>(null);
  const { conflicts, alone, work } = merge;
  const total = decidedOf(conflicts, work);
  const files = alone.map(asChangedFile);
  const seenFile = files.find((own) => own.path === seen);
  return (
    <aside
      aria-label={t("sessions.merge.files")}
      className="w-[280px] shrink-0 overflow-y-auto border-r border-border-hairline bg-surface-docked/70"
    >
      <Pane
        title={t("sessions.merge.needYou")}
        aside={t("sessions.merge.of", { decided: total.decided, all: total.all })}
      >
        <ul className="-mx-1.5">
          {conflicts.map((file) => {
            const own = decidedOf([file], work);
            const left = own.all - own.decided;
            return (
              <li key={file.path}>
                <button
                  type="button"
                  title={file.path}
                  aria-current={file.path === openPath ? "true" : undefined}
                  className={cn(
                    "flex w-full items-center gap-2 rounded-md px-1.5 py-1.5 text-left hover:bg-surface-interactive/60",
                    file.path === openPath && "bg-surface-interactive",
                  )}
                  onClick={() => onOpen(file.path)}
                >
                  <FileText className="size-3.5 shrink-0 text-text-muted" aria-hidden />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-[13px]">
                      {file.path.split("/").at(-1)}
                    </span>
                    <span className="block truncate text-xs text-text-muted">
                      {file.path.split("/").slice(0, -1).join("/")}
                    </span>
                  </span>
                  {left > 0 ? (
                    <Badge variant="warning">
                      {left}
                      <span className="sr-only">{t("sessions.merge.state.open")}</span>
                    </Badge>
                  ) : (
                    <>
                      <Check className="size-4 shrink-0 text-status-emerald" aria-hidden />
                      <span className="sr-only">{t("sessions.merge.state.decided")}</span>
                    </>
                  )}
                </button>
              </li>
            );
          })}
        </ul>
      </Pane>
      {files.length > 0 ? (
        <Pane title={t("sessions.merge.alone")} aside={files.length}>
          <RunFileList files={files} openPath={seen} onOpen={setSeen} />
        </Pane>
      ) : null}
      <Dialog open={seenFile !== undefined} onOpenChange={() => setSeen(null)}>
        <DialogContent
          aria-describedby={undefined}
          className="max-h-[85vh] overflow-y-auto sm:max-w-3xl"
        >
          <DialogHeader>
            <DialogTitle className="truncate">{seenFile?.path}</DialogTitle>
          </DialogHeader>
          {seenFile ? <ChangedFileView file={seenFile} /> : null}
        </DialogContent>
      </Dialog>
    </aside>
  );
}
