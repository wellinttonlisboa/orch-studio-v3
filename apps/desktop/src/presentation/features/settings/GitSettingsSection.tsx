import { Trans, useTranslation } from "react-i18next";
import { useGitSettings } from "@/application/useCases/projects/useGitSettings";
import { useSaveGitSettings } from "@/application/useCases/projects/useSaveGitSettings";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import type { GitChoices } from "@/domain/project/gitSettings";
import { GitBranchPicker } from "@/presentation/components/common/GitBranchPicker";
import { CommitInput } from "@/presentation/components/ui/commit-input";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useBackToGeneral } from "@/presentation/features/settings/useBackToGeneral";

/** Where the branches of the cards begin, and how they are called. */
export function GitSettingsSection({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const git = useGitSettings(level.projectId).data;
  const save = useSaveGitSettings(level.projectId);
  const backToGeneral = useBackToGeneral();
  const hub = useProjectsHub().data?.find((own) => own.id === level.projectId);
  const branches = hub ? [...hub.git.localBranches, ...hub.git.remoteBranches] : [];
  const isProject = level.projectId !== null;
  const disabled = !git || !level.prepared;

  const shown = (field: keyof GitChoices) => git?.own[field] ?? git?.inEffect?.[field] ?? "";
  const row = (field: keyof GitChoices, setting: string) => {
    const title = t(`settings.git.${field}`);
    const before = git?.own[field] ?? null;
    return {
      level,
      setting,
      title,
      text: t(`settings.git.${field}Text`),
      own: before !== null,
      disabled,
      onBack: () =>
        void backToGeneral(
          title,
          () => save.mutateAsync({ [field]: null }),
          () => save.mutate({ [field]: before }),
        ),
    };
  };
  const text = (field: keyof GitChoices) => (
    <CommitInput
      className="h-8 w-56 font-mono text-[13px] md:text-[13px]"
      aria-label={t(`settings.git.${field}`)}
      placeholder={isProject ? undefined : t("settings.git.unset")}
      value={shown(field)}
      disabled={disabled}
      data-testid={`settings-git-${field}`}
      // An empty field is no choice.
      onCommit={(value) => save.mutate({ [field]: value || null })}
    />
  );

  return (
    <SettingGroup
      title={t("settings.git.title")}
      place={isProject ? "team" : "computer"}
      data-testid="settings-git"
    >
      <SettingRow {...row("baseBranch", "git.base_branch")}>
        {isProject ? (
          <GitBranchPicker
            className="w-56"
            branchNames={branches}
            value={shown("baseBranch") || null}
            onValueChange={(branch) => {
              if (branch) {
                save.mutate({ baseBranch: branch });
              }
            }}
            disabled={disabled}
            data-testid="settings-git-baseBranch"
          />
        ) : (
          text("baseBranch")
        )}
      </SettingRow>
      <SettingRow
        {...row("branchNaming", "git.branch_naming")}
        text={
          <>
            <p>{t("settings.git.branchNamingText")}</p>
            {git?.exampleBranch ? (
              <p>
                <Trans
                  i18nKey="settings.git.example"
                  values={{ branch: git.exampleBranch }}
                  components={[<code key="branch" className="text-text-primary" />]}
                />
              </p>
            ) : null}
          </>
        }
      >
        {text("branchNaming")}
      </SettingRow>
      <SettingRow {...row("branchPrefix", "git.branch_prefix")}>{text("branchPrefix")}</SettingRow>
      <SettingRow {...row("remote", "git.remote")}>{text("remote")}</SettingRow>
    </SettingGroup>
  );
}
