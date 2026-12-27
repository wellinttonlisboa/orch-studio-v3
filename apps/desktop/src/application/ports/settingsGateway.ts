import type { TransportKind } from "@/application/ports/systemGateway";
import type { AppSettings } from "@/domain/settings/appSettings";
import type {
  ConversationChoices,
  ConversationDefaults,
} from "@/domain/settings/conversationDefaults";
import type { ProjectOverrides } from "@/domain/settings/projectOverrides";

/** Port for the settings of the app, general ones and of each project. */
export interface SettingsGateway {
  readonly kind: TransportKind;
  getAppSettings(): Promise<AppSettings>;
  updateAppSettings(settings: AppSettings): Promise<AppSettings>;
  /** How conversations begin in a project or, with null, in general. */
  getConversationDefaults(projectId: string | null): Promise<ConversationDefaults>;
  saveConversationDefaults(
    projectId: string | null,
    choices: ConversationChoices,
  ): Promise<ConversationDefaults>;
  /** What each project does in its own way. */
  listProjectOverrides(): Promise<ProjectOverrides[]>;
}
