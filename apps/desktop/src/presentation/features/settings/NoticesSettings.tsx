import { useTranslation } from "react-i18next";
import { useAttentionSettings } from "@/application/useCases/settings/useAttentionSettings";
import { useUpdateAttentionSettings } from "@/application/useCases/settings/useUpdateAttentionSettings";
import { generalNotice, type NoticeKind, withNotice } from "@/domain/settings/attentionSettings";
import { Switch } from "@/presentation/components/ui/switch";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useBackToGeneral } from "@/presentation/features/settings/useBackToGeneral";

const NOTICES: [NoticeKind, string][] = [
  ["needsYou", "notice.needs_you"],
  ["gateFailure", "notice.gate_failure"],
  ["automationFailure", "notice.automation_failure"],
];

/** What reaches the person when the app is not in front of them. */
export function NoticesSettings({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const settings = useAttentionSettings().data;
  const update = useUpdateAttentionSettings();
  const backToGeneral = useBackToGeneral();
  const { projectId } = level;

  return (
    <SettingGroup
      title={t("settings.notices.title")}
      place="computer"
      data-testid="settings-notices"
    >
      {NOTICES.map(([kind, setting]) => {
        const title = t(`settings.notices.${kind}`);
        const own = projectId === null ? null : (settings?.projects[projectId]?.[kind] ?? null);
        const inEffect = own ?? (settings ? generalNotice(settings, kind) : false);
        const answer = (value: boolean | null) =>
          update.mutateAsync((before) => withNotice(before, projectId, kind, value));
        const quietly = (value: boolean | null) => void answer(value).catch(() => undefined);
        return (
          <SettingRow
            key={kind}
            level={level}
            setting={setting}
            title={title}
            own={own !== null}
            onBack={() =>
              void backToGeneral(
                title,
                () => answer(null),
                () => quietly(own),
              )
            }
          >
            <Switch
              aria-label={title}
              checked={inEffect}
              disabled={!settings}
              data-testid={`settings-notice-${kind}`}
              onCheckedChange={quietly}
            />
          </SettingRow>
        );
      })}
    </SettingGroup>
  );
}
