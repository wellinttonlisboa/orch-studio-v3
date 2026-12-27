import { Undo2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { OtherProjects } from "@/presentation/features/settings/OtherProjects";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";

type SettingOriginProps = {
  level: SettingsLevel;
  setting: string;
  title: string;
  own: boolean;
  onBack: () => void;
  disabled?: boolean;
};

/** In a project, whether the value is its own. In general, which projects do not follow it. */
export function SettingOrigin({
  level,
  setting,
  title,
  own,
  onBack,
  disabled,
}: SettingOriginProps) {
  const { t } = useTranslation();
  if (level.projectId === null) {
    return <OtherProjects setting={setting} />;
  }
  if (!own) {
    return <span className="text-[13px] text-text-secondary">{t("settings.fromGeneral")}</span>;
  }
  return (
    <Button
      type="button"
      size="xs"
      variant="outline"
      className="border-accent-brand/45 bg-accent-brand/12 text-accent-brand-bright"
      aria-label={t("settings.backToGeneralOf", { name: title })}
      disabled={disabled}
      onClick={onBack}
    >
      <Undo2 aria-hidden />
      {t("settings.backToGeneral")}
    </Button>
  );
}
