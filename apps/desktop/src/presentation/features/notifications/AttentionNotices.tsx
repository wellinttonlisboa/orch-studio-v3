import { useTranslation } from "react-i18next";
import { useAttentionNotices } from "@/application/useCases/notifications/useAttentionNotices";
import { useOpenAttentionItem } from "@/presentation/features/notifications/useOpenAttentionItem";
import { useUiStore } from "@/stores/uiStore";

/** Shows nothing here: what needs the person goes to the notices of the system. */
export function AttentionNotices() {
  const { t } = useTranslation();
  const projectId = useUiStore((state) => state.activeProjectId);
  const open = useOpenAttentionItem();
  useAttentionNotices({
    projectId,
    say: (item) => ({ title: t(`settings.attention.kind.${item.kind}`), text: item.title }),
    open,
  });
  return null;
}
