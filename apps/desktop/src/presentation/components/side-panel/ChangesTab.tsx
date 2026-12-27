import { useTranslation } from "react-i18next";
import type { ChangedFile } from "@/domain/agentRun/agentRunTimeline";
import { ChangedFileView } from "@/presentation/components/agent-run/ChangedFileView";
import { RunFileList } from "@/presentation/components/agent-run/RunFileList";

type ChangesTabProps = {
  files: ChangedFile[];
  openPath: string | null;
  onOpen: (path: string) => void;
};

/** Files that changed, and what changed in one of them. */
export function ChangesTab({ files, openPath, onOpen }: ChangesTabProps) {
  const { t } = useTranslation();
  const open = files.find((file) => file.path === openPath) ?? files[0];
  if (!open) {
    return <p className="p-3 text-[13px] text-text-secondary">{t("sidePanel.noChanges")}</p>;
  }
  return (
    <div className="space-y-3 p-3">
      <RunFileList files={files} openPath={open.path} onOpen={onOpen} />
      <ChangedFileView file={open} />
    </div>
  );
}
