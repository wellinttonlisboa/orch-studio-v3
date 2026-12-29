import { useTranslation } from "react-i18next";
import { useIssueSource } from "@/application/useCases/issue/useIssueSource";
import { useSaveIssueSource } from "@/application/useCases/issue/useSaveIssueSource";
import { useTrackerAccount } from "@/application/useCases/issue/useTrackerAccount";
import { CommitInput } from "@/presentation/components/ui/commit-input";
import { IssueCardLabelsGroup } from "@/presentation/features/settings/IssueCardLabelsGroup";
import { IssueKeyRow } from "@/presentation/features/settings/IssueKeyRow";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import { SettingSelect } from "@/presentation/features/settings/SettingSelect";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";

const NONE = "__none__";

type IssuesSettingsProps = { level: SettingsLevel; projectId: string };

/** Where the issues come from, the key of the person, and which label their cards get. */
export function IssuesSettings({ level, projectId }: IssuesSettingsProps) {
  const { t } = useTranslation();
  const query = useIssueSource(projectId);
  const source = query.data ?? null;
  const kept = source?.key === "kept";
  const account = useTrackerAccount(projectId, kept);
  const save = useSaveIssueSource(projectId);
  const projects = account.data?.projects ?? [];
  const project = source?.project ?? null;
  // One that the person cannot open is still the choice of the team.
  const known = projects.some((own) => own.id === project?.id);
  const options = project && !known ? [project, ...projects] : projects;
  const disabled = !level.prepared || query.isPending || save.isPending;

  return (
    <div className="space-y-6">
      <SettingGroup
        title={t("settings.issues.from")}
        place="team"
        data-testid="settings-issue-source"
      >
        <SettingRow
          level={level}
          setting="issues.address"
          title={t("settings.issues.address")}
          text={
            source && !source.encrypted ? (
              <span className="text-status-amber">{t("settings.issues.notEncrypted")}</span>
            ) : (
              t("settings.issues.addressText")
            )
          }
        >
          <CommitInput
            className="h-8 w-[300px] font-mono text-[13px] md:text-[13px]"
            aria-label={t("settings.issues.address")}
            placeholder="https://redmine.example.com"
            value={source?.address ?? ""}
            disabled={disabled}
            onCommit={(address) => save.mutate({ address })}
            data-testid="settings-issue-address"
          />
        </SettingRow>
        <SettingRow
          level={level}
          setting="issues.project"
          title={t("settings.issues.project")}
          text={t(kept ? "settings.issues.projectText" : "settings.issues.projectNeedsKey")}
        >
          <SettingSelect
            label={t("settings.issues.project")}
            value={project ? String(project.id) : NONE}
            options={[
              ...(project ? [] : [{ value: NONE, label: t("settings.issues.pickProject") }]),
              ...options.map((own) => ({ value: String(own.id), label: own.name })),
            ]}
            disabled={disabled || !account.data}
            onChange={(id) =>
              save.mutate({ project: options.find((own) => String(own.id) === id) ?? null })
            }
            testId="settings-issue-project"
          />
        </SettingRow>
      </SettingGroup>
      {source ? (
        <SettingGroup title={t("settings.issues.access")} place="computer">
          <IssueKeyRow
            // Another address begins without what was typed for the last one.
            key={source.address}
            level={level}
            projectId={projectId}
            source={source}
            person={account.data?.person ?? null}
            problem={account.error}
          />
        </SettingGroup>
      ) : null}
      {source?.project && kept ? (
        <IssueCardLabelsGroup
          projectId={projectId}
          chosen={source.cardLabels}
          disabled={disabled}
          onChange={(cardLabels) => save.mutate({ cardLabels })}
        />
      ) : null}
    </div>
  );
}
