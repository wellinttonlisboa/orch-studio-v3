import { Inbox } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useNeedsYouAcrossProjects } from "@/application/useCases/needsYou/useNeedsYouAcrossProjects";
import { useProjects } from "@/application/useCases/useProjects";
import { destinationOfNeedsYouItem } from "@/domain/needsYou/destinationOfNeedsYouItem";
import { CardListItem } from "@/presentation/components/common/CardListItem";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
import { needsYouItemWords } from "@/presentation/features/needs-you/needsYouItemWords";
import { useNeedsYouNavigate } from "@/presentation/features/needs-you/useNeedsYouNavigate";
import { useUiStore } from "@/stores/uiStore";

/** Full Needs you inbox. */
export function NeedsYouPage() {
  const { t } = useTranslation();
  const needsYou = useNeedsYouAcrossProjects();
  const projects = useProjects().data ?? [];
  const go = useNeedsYouNavigate();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);

  if (needsYou.loading) {
    return <p className="p-4 text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  if (needsYou.total === 0) {
    return (
      <ShellEmptyState
        testId="needs-you-empty"
        icon={Inbox}
        title={t("needsYou.empty.title")}
        description={t("needsYou.empty.description")}
      />
    );
  }

  return (
    <section className="mx-auto w-full max-w-3xl space-y-3 p-4" data-testid="needs-you-page">
      <header>
        <h1 className="text-lg font-semibold">{t("nav.needsYou")}</h1>
        <p className="text-sm text-text-muted">
          {t("needsYou.page.count", { count: needsYou.total })}
        </p>
      </header>
      <ul>
        {needsYou.items.map((row) => {
          const words = needsYouItemWords(row.item, t);
          const project = projects.find((own) => own.id === row.projectId);
          return (
            <li key={`${row.projectId}-${words.title}-${row.item.group}`}>
              <CardListItem
                title={words.title}
                detail={`${project?.displayName ?? row.projectId}${words.subtitle ? ` · ${words.subtitle}` : ""}`}
                tone="amber"
                density="list"
                onSelect={() => {
                  setActiveProjectId(row.projectId);
                  go(destinationOfNeedsYouItem(row.item));
                }}
              />
            </li>
          );
        })}
      </ul>
    </section>
  );
}
