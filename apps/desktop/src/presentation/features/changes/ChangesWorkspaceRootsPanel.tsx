import { useTranslation } from "react-i18next";
import { useAdditionalRoots } from "@/application/useCases/worktree/useAdditionalRoots";
import { PanelHeader } from "@/presentation/components/ui/panel-header";

type ChangesWorkspaceRootsPanelProps = {
  projectId: string;
};

export function ChangesWorkspaceRootsPanel({ projectId }: ChangesWorkspaceRootsPanelProps) {
  const { t } = useTranslation();
  const rootsQuery = useAdditionalRoots(projectId);
  const roots = rootsQuery.data ?? [];

  return (
    <section className="space-y-3" data-testid="changes-workspace-roots">
      <PanelHeader title={t("changes.roots.title")} description={t("changes.roots.subtitle")} />
      {rootsQuery.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {roots.length === 0 && !rootsQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("changes.roots.empty")}</p>
      ) : null}
      <ul className="space-y-2">
        {roots.map((root) => (
          <li
            key={root.id}
            className="rounded-md border border-border-subtle px-3 py-2 text-sm"
            data-testid={`changes-workspace-root-${root.id}`}
          >
            <span className="font-medium">{root.label}</span>
            <span className="ml-2 font-mono text-xs text-text-muted">{root.path}</span>
            {root.readOnly ? (
              <span className="ml-2 text-xs text-text-secondary">
                ({t("changes.roots.readOnly")})
              </span>
            ) : null}
          </li>
        ))}
      </ul>
    </section>
  );
}
