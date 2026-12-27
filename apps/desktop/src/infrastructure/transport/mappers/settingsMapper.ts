import type { PermissionMode } from "@/domain/permissions/interactiveApproval";
import type {
  AppSettings,
  LanguagePreference,
  ThemePreference,
} from "@/domain/settings/appSettings";
import type {
  ConversationChoices,
  ConversationDefaults,
  SeparateCopy,
} from "@/domain/settings/conversationDefaults";
import type { ProjectOverrides } from "@/domain/settings/projectOverrides";
import type {
  AppSettingsDto,
  ConversationChoicesDto,
  ConversationDefaultsDto,
  ProjectOverridesDto,
} from "@/infrastructure/generated/bindings";

export function mapAppSettings(dto: AppSettingsDto): AppSettings {
  return {
    theme: dto.theme as ThemePreference,
    language: dto.language as LanguagePreference,
    developerName: dto.developer_name ?? undefined,
    developerEmail: dto.developer_email ?? undefined,
    developerHandle: dto.developer_handle ?? undefined,
  };
}

export function toAppSettingsDto(settings: AppSettings): AppSettingsDto {
  return {
    theme: settings.theme,
    language: settings.language,
    developer_name: settings.developerName ?? null,
    developer_email: settings.developerEmail ?? null,
    developer_handle: settings.developerHandle ?? null,
  };
}

function mapConversationChoices(dto: ConversationChoicesDto): ConversationChoices {
  return {
    provider: dto.provider ?? null,
    permission: (dto.permission as PermissionMode | null | undefined) ?? null,
    separateCopy: (dto.separate_copy as SeparateCopy | null | undefined) ?? null,
  };
}

export function mapConversationDefaults(dto: ConversationDefaultsDto): ConversationDefaults {
  return {
    own: mapConversationChoices(dto.own),
    inEffect: mapConversationChoices(dto.in_effect),
  };
}

export function toConversationChoicesDto(own: ConversationChoices): ConversationChoicesDto {
  return {
    provider: own.provider,
    permission: own.permission,
    separate_copy: own.separateCopy,
  };
}

export function mapProjectOverrides(dto: ProjectOverridesDto): ProjectOverrides {
  return {
    projectId: dto.project_id,
    name: dto.name,
    settings: dto.settings,
    commandsToConfirm: dto.commands_to_confirm,
  };
}
