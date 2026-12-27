import { useTranslation } from "react-i18next";
import { useConversationDefaults } from "@/application/useCases/settings/useConversationDefaults";
import { useSaveConversationDefaults } from "@/application/useCases/settings/useSaveConversationDefaults";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { PermissionMode } from "@/domain/permissions/interactiveApproval";
import {
  type ConversationChoices,
  FIRST_PERMISSION,
  FIRST_SEPARATE_COPY,
  SEPARATE_COPIES,
  type SeparateCopy,
} from "@/domain/settings/conversationDefaults";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import { SettingSelect } from "@/presentation/features/settings/SettingSelect";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useBackToGeneral } from "@/presentation/features/settings/useBackToGeneral";

const LAST_USED = "__last_used__";
const PERMISSIONS: PermissionMode[] = ["read_only", "approval_required", "workspace_write"];

/** How a new conversation begins. */
export function ConversationDefaultsGroup({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const defaults = useConversationDefaults(level.projectId).data;
  const save = useSaveConversationDefaults(level.projectId);
  const backToGeneral = useBackToGeneral();
  const agents = useDetectedAgents().data?.agents ?? [];

  const own = defaults?.own;
  const inEffect = defaults?.inEffect;
  const provider = inEffect?.provider ?? LAST_USED;
  const lastUsed = { value: LAST_USED, label: t("settings.conversation.lastUsed") };
  const clis = agents
    .filter((agent) => agent.installed || agent.kind === provider)
    .map((agent) => ({ value: agent.kind, label: agent.displayName }));

  const row = (field: keyof ConversationChoices, setting: string) => {
    const title = t(`settings.conversation.${field}`);
    return {
      level,
      setting,
      title,
      text: t(`settings.conversation.${field}Text`),
      own: (own?.[field] ?? null) !== null,
      onBack: () =>
        void backToGeneral(
          title,
          () => save.mutateAsync({ [field]: null }),
          () => save.mutate({ [field]: own?.[field] ?? null }),
        ),
    };
  };

  return (
    <SettingGroup
      title={t("settings.conversation.title")}
      place="computer"
      data-testid="settings-conversations"
    >
      <SettingRow {...row("provider", "conversation.provider")}>
        <SettingSelect
          label={t("settings.conversation.provider")}
          value={provider}
          // A project cannot ask for the last one when the general setting names another.
          options={level.projectId === null || provider === LAST_USED ? [lastUsed, ...clis] : clis}
          onChange={(next) => save.mutate({ provider: next === LAST_USED ? null : next })}
          disabled={!defaults}
          testId="settings-conversation-provider"
        />
      </SettingRow>
      <SettingRow {...row("permission", "conversation.permission")}>
        <SettingSelect
          label={t("settings.conversation.permission")}
          value={inEffect?.permission ?? FIRST_PERMISSION}
          options={PERMISSIONS.map((value) => ({
            value,
            label: t(`sessions.permission.${value}`),
          }))}
          onChange={(next) => save.mutate({ permission: next as PermissionMode })}
          disabled={!defaults}
          testId="settings-conversation-permission"
        />
      </SettingRow>
      <SettingRow {...row("separateCopy", "conversation.separate_copy")}>
        <SettingSelect
          label={t("settings.conversation.separateCopy")}
          value={inEffect?.separateCopy ?? FIRST_SEPARATE_COPY}
          options={SEPARATE_COPIES.map((value) => ({
            value,
            label: t(`settings.conversation.copy.${value}`),
          }))}
          onChange={(next) => save.mutate({ separateCopy: next as SeparateCopy })}
          disabled={!defaults}
          testId="settings-conversation-copy"
        />
      </SettingRow>
    </SettingGroup>
  );
}
