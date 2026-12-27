import { useTranslation } from "react-i18next";
import { useAttentionNotices } from "@/application/useCases/notifications/useAttentionNotices";
import { useProjects } from "@/application/useCases/useProjects";
import { useOpenAttentionItem } from "@/presentation/features/notifications/useOpenAttentionItem";
import { useUiStore } from "@/stores/uiStore";

/** Shows nothing here: what needs the person goes to the notices of the system. */
export function AttentionNotices() {
  const { t } = useTranslation();
  const activeProjectId = useUiStore((state) => state.activeProjectId);
  const projects = useProjects().data;
  const open = useOpenAttentionItem();
  useAttentionNotices({
    say: (item) => {
      const project = projects?.find((own) => own.id === item.projectId);
      const elsewhere = item.projectId !== activeProjectId && project;
      return {
        title: t(`settings.attention.kind.${item.kind}`),
        text: elsewhere ? `${project.displayName} · ${item.title}` : item.title,
      };
    },
    open,
  });
  return null;
}
