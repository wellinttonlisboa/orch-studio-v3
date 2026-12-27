import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useUpdateProjectGitPolicy } from "@/application/useCases/projects/useUpdateProjectGitPolicy";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { GitBranchPicker } from "@/presentation/components/common/GitBranchPicker";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { SettingsAdditionalRootsSection } from "@/presentation/features/settings/SettingsAdditionalRootsSection";

type SettingsProjectGitSectionProps = {
  activeProjectId: string | null;
};

export function SettingsProjectGitSection({ activeProjectId }: SettingsProjectGitSectionProps) {
  const { t } = useTranslation();
  const hubQuery = useProjectsHub();
  const updatePolicy = useUpdateProjectGitPolicy();

  const entry = useMemo(
    () => hubQuery.data?.find((row) => row.id === activeProjectId) ?? null,
    [activeProjectId, hubQuery.data],
  );

  const branchOptions = useMemo(() => {
    if (!entry) {
      return [];
    }
    return [...entry.git.localBranches, ...entry.git.remoteBranches];
  }, [entry]);

  const [defaultRemote, setDefaultRemote] = useState("origin");
  const [defaultBaseBranch, setDefaultBaseBranch] = useState<string | null>(null);
  const [branchPrefix, setBranchPrefix] = useState("");

  useEffect(() => {
    if (!entry) {
      return;
    }
    setDefaultRemote(entry.git.defaultRemote ?? "origin");
    setDefaultBaseBranch(entry.git.baseBranch ?? entry.git.localBranches[0] ?? null);
    setBranchPrefix("");
  }, [entry]);

  if (!activeProjectId) {
    return (
      <section className="space-y-2">
        <PanelHeader
          title={t("settings.projectGit.title")}
          description={t("settings.projectGit.subtitle")}
        />
        <p className="text-sm text-text-secondary">{t("settings.projectGit.noActiveProject")}</p>
      </section>
    );
  }

  if (!entry?.layout.initialized) {
    return (
      <section className="space-y-4">
        <PanelHeader
          title={t("settings.projectGit.title")}
          description={t("settings.projectGit.subtitle")}
        />
        <p className="text-sm text-text-secondary">{t("settings.projectGit.initializeFirst")}</p>
        <SettingsAdditionalRootsSection activeProjectId={activeProjectId} />
      </section>
    );
  }

  const onSave = () => {
    if (!defaultBaseBranch) {
      return;
    }
    const base = defaultBaseBranch;
    void updatePolicy.mutateAsync({
      projectId: activeProjectId,
      policy: {
        defaultRemote: defaultRemote.trim() || "origin",
        defaultBaseBranch: base,
        cardBaseBranches: [
          { cardType: "feat", baseBranch: base },
          { cardType: "fix", baseBranch: base },
          { cardType: "chore", baseBranch: base },
          { cardType: "hotfix", baseBranch: "main" },
        ],
        branchPrefix: branchPrefix.trim() ? branchPrefix.trim() : undefined,
      },
    });
  };

  return (
    <section className="space-y-4">
      <PanelHeader
        title={t("settings.projectGit.title")}
        description={t("settings.projectGit.subtitle")}
      />
      <div className="grid gap-4 md:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor="settings-git-remote">{t("settings.projectGit.defaultRemote")}</Label>
          <Input
            id="settings-git-remote"
            value={defaultRemote}
            onChange={(event) => setDefaultRemote(event.target.value)}
            aria-label={t("settings.projectGit.defaultRemote")}
          />
        </div>
        <div className="space-y-2">
          <Label>{t("settings.projectGit.defaultBaseBranch")}</Label>
          <GitBranchPicker
            branchNames={branchOptions}
            value={defaultBaseBranch}
            onValueChange={setDefaultBaseBranch}
            placeholderKey="settings.projectGit.baseBranchPlaceholder"
            searchPlaceholderKey="settings.projectGit.baseBranchSearch"
            emptyLabelKey="settings.projectGit.baseBranchEmpty"
            data-testid="settings-git-base-branch"
          />
        </div>
        <div className="space-y-2 md:col-span-2">
          <Label htmlFor="settings-git-prefix">{t("settings.projectGit.branchPrefix")}</Label>
          <Input
            id="settings-git-prefix"
            value={branchPrefix}
            onChange={(event) => setBranchPrefix(event.target.value)}
            placeholder={t("settings.projectGit.branchPrefixPlaceholder")}
            aria-label={t("settings.projectGit.branchPrefix")}
          />
        </div>
      </div>
      <Button
        type="button"
        size="sm"
        onClick={onSave}
        disabled={updatePolicy.isPending || !defaultBaseBranch}
        data-testid="settings-git-save"
      >
        {updatePolicy.isPending ? t("state.loading") : t("settings.projectGit.save")}
      </Button>
      <SettingsAdditionalRootsSection activeProjectId={activeProjectId} />
    </section>
  );
}
