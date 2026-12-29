import { useTranslation } from "react-i18next";
import { useLabelGroups } from "@/application/useCases/board/useLabelGroups";
import { useIssueFilters } from "@/application/useCases/issue/useIssueFilters";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingSelect } from "@/presentation/features/settings/SettingSelect";

const NONE = "__none__";

type IssueCardLabelsGroupProps = {
  projectId: string;
  /** Id of a label by the name of the type of the issue. */
  chosen: Record<string, string>;
  disabled: boolean;
  onChange: (chosen: Record<string, string>) => void;
};

/** Which label the card of each type of issue gets. */
export function IssueCardLabelsGroup({
  projectId,
  chosen,
  disabled,
  onChange,
}: IssueCardLabelsGroupProps) {
  const { t } = useTranslation();
  const kinds = useIssueFilters(projectId, true).data?.kinds ?? [];
  const labels = (useLabelGroups(projectId).data ?? []).flatMap((group) => group.labels);
  if (kinds.length === 0 || labels.length === 0) {
    return null;
  }
  const pick = (kind: string, label: string) => {
    const { [kind]: _before, ...others } = chosen;
    onChange(label === NONE ? others : { ...others, [kind]: label });
  };
  return (
    <SettingGroup
      title={t("settings.issues.cardLabels")}
      place="team"
      data-testid="settings-issue-labels"
    >
      {kinds.map(({ id, name }) => (
        <div key={id} className="flex items-center justify-between gap-3 px-4 py-2">
          <span className="text-sm font-medium">{name}</span>
          <SettingSelect
            label={t("settings.issues.cardLabelOf", { kind: name })}
            value={labels.some((own) => own.id === chosen[name]) ? (chosen[name] ?? NONE) : NONE}
            options={[
              { value: NONE, label: t("settings.issues.noLabel") },
              ...labels.map((own) => ({ value: own.id, label: own.name })),
            ]}
            disabled={disabled}
            onChange={(label) => pick(name, label)}
          />
        </div>
      ))}
    </SettingGroup>
  );
}
