import { ConversationDefaultsGroup } from "@/presentation/features/settings/ConversationDefaultsGroup";
import { StageAgentsGroup } from "@/presentation/features/settings/StageAgentsGroup";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";

/** Who works in the conversations and in the stages. */
export function AgentsSettings({ level }: { level: SettingsLevel }) {
  return (
    <div className="space-y-6">
      <ConversationDefaultsGroup level={level} />
      <StageAgentsGroup level={level} />
    </div>
  );
}
