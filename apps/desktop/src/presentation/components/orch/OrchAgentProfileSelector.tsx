import { useTranslation } from "react-i18next";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";
import {
  OrchEntityPicker,
  type OrchEntityPickerItem,
} from "@/presentation/components/orch/OrchEntityPicker";

type OrchAgentProfileSelectorProps = {
  profiles: AgentProfile[];
  value: string | null;
  onValueChange: (slug: string | null) => void;
  disabled?: boolean;
  "data-testid"?: string;
};

export function OrchAgentProfileSelector({
  profiles,
  value,
  onValueChange,
  disabled,
  "data-testid": testId = "orch-agent-profile-selector",
}: OrchAgentProfileSelectorProps) {
  const { t } = useTranslation();
  const items: OrchEntityPickerItem[] = profiles.map((profile) => ({
    id: profile.slug,
    label: profile.name,
    subtitle: profile.role,
    badge: profile.slug,
  }));

  return (
    <OrchEntityPicker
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
