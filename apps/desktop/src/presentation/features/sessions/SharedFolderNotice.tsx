import { Folder } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import { Notice } from "@/presentation/components/ui/notice";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Tells that another agent works in the folder of the project. */
export function SharedFolderNotice({ agent }: { agent: WorkingAgent }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const cliName = useCliName();
  return (
    <Notice
      icon={Folder}
      tone="you"
      role="status"
      title={t("sessions.shared.title", { cli: cliName(agent.run.providerSlug) })}
    >
      {t("sessions.shared.text", {
        title: agent.title,
        time: formats.duration(Date.now() - agent.run.startedAtUnixMs),
      })}
    </Notice>
  );
}
