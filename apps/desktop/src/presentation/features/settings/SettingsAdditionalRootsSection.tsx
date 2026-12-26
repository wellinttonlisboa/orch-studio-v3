import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAddAdditionalRoot } from "@/application/useCases/worktree/useAddAdditionalRoot";
import { useAdditionalRoots } from "@/application/useCases/worktree/useAdditionalRoots";
import { useRemoveAdditionalRoot } from "@/application/useCases/worktree/useRemoveAdditionalRoot";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";

type SettingsAdditionalRootsSectionProps = {
  activeProjectId: string | null;
};

export function SettingsAdditionalRootsSection({
  activeProjectId,
}: SettingsAdditionalRootsSectionProps) {
  const { t } = useTranslation();
  const rootsQuery = useAdditionalRoots(activeProjectId);
  const addRoot = useAddAdditionalRoot(activeProjectId);
  const removeRoot = useRemoveAdditionalRoot(activeProjectId);
  const [label, setLabel] = useState("");
  const [path, setPath] = useState("");

  const roots = useMemo(() => rootsQuery.data ?? [], [rootsQuery.data]);

  if (!activeProjectId) {
    return null;
  }

  const onAdd = () => {
    const trimmedPath = path.trim();
    const trimmedLabel = label.trim() || trimmedPath;
    if (!trimmedPath) {
      return;
    }
    const id = `root-${Date.now()}`;
    void addRoot.mutateAsync({
      id,
      label: trimmedLabel,
      path: trimmedPath,
      readOnly: false,
      overlayMode: "merge",
    });
    setLabel("");
    setPath("");
  };

  return (
    <section className="space-y-4" data-testid="settings-additional-roots">
      <PanelHeader
        title={t("settings.projectGit.additionalRoots.title")}
        description={t("settings.projectGit.additionalRoots.subtitle")}
      />
      {roots.length === 0 ? (
        <p className="text-sm text-text-secondary">
          {t("settings.projectGit.additionalRoots.empty")}
        </p>
      ) : (
        <ul className="space-y-2">
          {roots.map((root) => (
            <li
              key={root.id}
              className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-subtle px-3 py-2 text-sm"
              data-testid={`settings-additional-root-${root.id}`}
            >
              <div>
                <span className="font-medium">{root.label}</span>
                <span className="ml-2 font-mono text-xs text-text-muted">{root.path}</span>
              </div>
              <Button
                type="button"
                size="sm"
                variant="outline"
                disabled={removeRoot.isPending}
                data-testid={`settings-additional-root-remove-${root.id}`}
                onClick={() => void removeRoot.mutateAsync(root.id)}
              >
                {t("settings.projectGit.additionalRoots.remove")}
              </Button>
            </li>
          ))}
        </ul>
      )}
      <div className="grid gap-3 md:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor="additional-root-label">
            {t("settings.projectGit.additionalRoots.label")}
          </Label>
          <Input
            id="additional-root-label"
            value={label}
            onChange={(event) => setLabel(event.target.value)}
            aria-label={t("settings.projectGit.additionalRoots.label")}
            data-testid="settings-additional-root-label"
          />
        </div>
        <div className="space-y-2 md:col-span-2">
          <Label htmlFor="additional-root-path">
            {t("settings.projectGit.additionalRoots.path")}
          </Label>
          <Input
            id="additional-root-path"
            value={path}
            onChange={(event) => setPath(event.target.value)}
            placeholder={t("settings.projectGit.additionalRoots.pathPlaceholder")}
            aria-label={t("settings.projectGit.additionalRoots.path")}
            data-testid="settings-additional-root-path"
          />
        </div>
      </div>
      <Button
        type="button"
        size="sm"
        disabled={addRoot.isPending || !path.trim()}
        data-testid="settings-additional-root-add"
        onClick={onAdd}
      >
        {t("settings.projectGit.additionalRoots.add")}
      </Button>
    </section>
  );
}
