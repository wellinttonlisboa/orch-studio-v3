import { useTranslation } from "react-i18next";
import { useIssueFilters } from "@/application/useCases/issue/useIssueFilters";
import type { CardType } from "@/domain/board/cardType";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingSelect } from "@/presentation/features/settings/SettingSelect";

const CARD_TYPES: CardType[] = ["feature", "bug", "hotfix", "chore"];

type IssueCardTypesGroupProps = {
  projectId: string;
  /** By the name of the type of the issue. */
  chosen: Record<string, CardType>;
  disabled: boolean;
  onChange: (chosen: Record<string, CardType>) => void;
};

/** Which type of card comes from each type of issue. */
export function IssueCardTypesGroup({
  projectId,
  chosen,
  disabled,
  onChange,
}: IssueCardTypesGroupProps) {
  const { t } = useTranslation();
  const kinds = useIssueFilters(projectId, true).data?.kinds ?? [];
  if (kinds.length === 0) {
    return null;
  }
  return (
    <SettingGroup
      title={t("settings.issues.cardTypes")}
      place="team"
      data-testid="settings-issue-types"
    >
      {kinds.map(({ id, name }) => (
        <div key={id} className="flex items-center justify-between gap-3 px-4 py-2">
          <span className="text-sm font-medium">{name}</span>
          <SettingSelect
            label={t("settings.issues.cardTypeOf", { kind: name })}
            value={chosen[name] ?? "feature"}
            options={CARD_TYPES.map((value) => ({ value, label: t(`board.card.type.${value}`) }))}
            disabled={disabled}
            onChange={(type) => onChange({ ...chosen, [name]: type as CardType })}
          />
        </div>
      ))}
    </SettingGroup>
  );
}
