import type {
  AppSettings,
  LanguagePreference,
  ThemePreference,
} from "@/domain/settings/appSettings";
import type { AppSettingsDto } from "@/infrastructure/generated/bindings";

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
