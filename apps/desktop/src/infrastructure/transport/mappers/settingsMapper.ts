import type {
  AppSettings,
  LanguagePreference,
  ProjectAgentDefaults,
  ThemePreference,
  WorkflowStage,
} from "@/domain/settings/appSettings";
import type { AppSettingsDto, ProjectAgentDefaultsDto } from "@/infrastructure/generated/bindings";

function mapStageMap(
  raw: Record<string, string> | undefined,
): Partial<Record<WorkflowStage, string>> {
  if (!raw) return {};
  const out: Partial<Record<WorkflowStage, string>> = {};
  for (const [key, value] of Object.entries(raw)) {
    if (key === "plan" || key === "implement" || key === "review") {
      out[key] = value;
    }
  }
  return out;
}

export function mapAppSettings(dto: AppSettingsDto): AppSettings {
  return {
    theme: dto.theme as ThemePreference,
    language: dto.language as LanguagePreference,
    developerName: dto.developer_name ?? undefined,
    developerEmail: dto.developer_email ?? undefined,
    developerHandle: dto.developer_handle ?? undefined,
    globalAgentKind: dto.global_agent_kind ?? undefined,
    stageAgentKinds: mapStageMap(dto.stage_agent_kinds),
  };
}

export function toAppSettingsDto(settings: AppSettings): AppSettingsDto {
  const stage_agent_kinds: Record<string, string> = {};
  for (const [stage, slug] of Object.entries(settings.stageAgentKinds)) {
    if (slug) stage_agent_kinds[stage] = slug;
  }
  return {
    theme: settings.theme,
    language: settings.language,
    developer_name: settings.developerName ?? null,
    developer_email: settings.developerEmail ?? null,
    developer_handle: settings.developerHandle ?? null,
    global_agent_kind: settings.globalAgentKind ?? null,
    stage_agent_kinds,
  };
}

export function mapProjectAgentDefaults(dto: ProjectAgentDefaultsDto): ProjectAgentDefaults {
  return {
    projectAgentKind: dto.project_agent_kind ?? undefined,
    stageAgentKinds: mapStageMap(dto.stage_agent_kinds),
  };
}

export function toProjectAgentDefaultsDto(defaults: ProjectAgentDefaults): ProjectAgentDefaultsDto {
  const stage_agent_kinds: Record<string, string> = {};
  for (const [stage, slug] of Object.entries(defaults.stageAgentKinds)) {
    if (slug) stage_agent_kinds[stage] = slug;
  }
  return {
    project_agent_kind: defaults.projectAgentKind ?? null,
    stage_agent_kinds,
  };
}
