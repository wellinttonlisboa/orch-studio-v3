import { useTranslation } from "react-i18next";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";
import { EntityPicker, type EntityPickerItem } from "@/presentation/components/common/EntityPicker";
import { agentProfileName, agentProfileRole } from "@/presentation/lib/agentProfileTexts";

type AgentProfileSelectorProps = {
  profiles: AgentProfile[];
  value: string | null;
  onValueChange: (slug: string | null) => void;
  disabled?: boolean;
  "data-testid"?: string;
};

export function AgentProfileSelector({
  profiles,
  value,
  onValueChange,
  disabled,
  "data-testid": testId = "agent-profile-selector",
}: AgentProfileSelectorProps) {
  const { t } = useTranslation();
  const items: EntityPickerItem[] = profiles.map((profile) => ({
    id: profile.slug,
    label: agentProfileName(profile, t),
    subtitle: agentProfileRole(profile, t),
    badge: profile.slug,
  }));

  return (
    <EntityPicker
      mode="single"
      items={items}
      value={value}
      onValueChange={onValueChange}
      allowClear
      clearLabel={t("agentProfiles.selector.clear")}
      placeholder={t("agentProfiles.selector.placeholder")}
      searchPlaceholder={t("agentProfiles.selector.searchPlaceholder")}
      emptyLabel={t("agentProfiles.selector.empty")}
      disabled={disabled}
      data-testid={testId}
    />
  );
}
