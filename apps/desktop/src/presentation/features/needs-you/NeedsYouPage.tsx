import { Inbox } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useNeedsYouAcrossProjects } from "@/application/useCases/needsYou/useNeedsYouAcrossProjects";
import { useProjects } from "@/application/useCases/useProjects";
import { destinationOfNeedsYouItem } from "@/domain/needsYou/destinationOfNeedsYouItem";
import { IdeEmptyState } from "@/presentation/features/ide/IdeEmptyState";
import { needsYouItemWords } from "@/presentation/features/needs-you/needsYouItemWords";
import { useNeedsYouNavigate } from "@/presentation/features/needs-you/useNeedsYouNavigate";
import { useUiStore } from "@/stores/uiStore";

/** Full Needs you inbox hosted as an editor tab. */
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
      <IdeEmptyState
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
      <ul className="space-y-2">
        {needsYou.items.map((row) => {
          const words = needsYouItemWords(row.item, t);
          const project = projects.find((own) => own.id === row.projectId);
          return (
            <li key={`${row.projectId}-${words.title}-${row.item.group}`}>
              <button
                type="button"
                className="flex w-full flex-col rounded-lg border border-border-hairline bg-surface-elevated px-3 py-2 text-left hover:bg-surface-interactive"
                onClick={() => {
                  setActiveProjectId(row.projectId);
                  go(destinationOfNeedsYouItem(row.item));
                }}
              >
                <span className="text-sm font-medium text-text-primary">{words.title}</span>
                <span className="text-[11px] text-text-muted">
                  {project?.displayName ?? row.projectId}
                  {words.subtitle ? ` · ${words.subtitle}` : ""}
                </span>
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
