import type { EffectiveItem } from "@/domain/registry/effectiveItem";
import type { ItemKind } from "@/domain/registry/itemKind";
import type { Registry } from "@/domain/registry/registry";
import type { ItemOrigin, RegistryLayer } from "@/domain/registry/registryLayer";
import type { RegistryOverview } from "@/domain/registry/registryOverview";
import type { RegistryStatus } from "@/domain/registry/registryStatus";
import type {
  EffectiveItemDto,
  RegistryDto,
  RegistryOverviewDto,
} from "@/infrastructure/generated/bindings";

function asLayer(value: string): RegistryLayer {
  if (value === "user" || value === "workspace") {
    return value;
  }
  return "organization";
}

function asOrigin(value: string): ItemOrigin {
  if (value === "project" || value === "user" || value === "workspace") {
    return value;
  }
  return "organization";
}

function asKind(value: string): ItemKind {
  if (value === "rule" || value === "hook" || value === "workflow" || value === "profile") {
    return value;
  }
  return "skill";
}

function asStatus(value: string): RegistryStatus {
  if (value === "updates_available" || value === "error") {
    return value;
  }
  return "up_to_date";
}

export function mapRegistry(dto: RegistryDto): Registry {
  return {
    id: dto.id,
    name: dto.name,
    url: dto.url,
    displayUrl: dto.display_url,
    gitRef: dto.git_ref,
    refIsTag: dto.ref_is_tag,
    layer: asLayer(dto.layer),
    commit: dto.commit ?? null,
    commitShort: dto.commit_short ?? null,
    lastSyncUnixMs: dto.last_sync_unix_ms ?? null,
    status: asStatus(dto.status),
    errorCode: dto.error_code ?? null,
  };
}

export function mapEffectiveItem(dto: EffectiveItemDto): EffectiveItem {
  return {
    kind: asKind(dto.kind),
    slug: dto.slug,
    description: dto.description,
    version: dto.version,
    origin: asOrigin(dto.origin),
    resolution:
      dto.resolution === "overrides" || dto.resolution === "pinned" ? dto.resolution : "inherited",
    overridesOrigin: dto.overrides_origin ? asOrigin(dto.overrides_origin) : null,
    overridesVersion: dto.overrides_version ?? null,
    pinnedCommit: dto.pinned_commit ?? null,
    pinned: dto.pinned,
    localOverride: dto.local_override,
  };
}

export function mapRegistryOverview(dto: RegistryOverviewDto): RegistryOverview {
  return {
    registries: dto.registries.map(mapRegistry),
    skills: dto.skills.map(mapEffectiveItem),
    rules: dto.rules.map(mapEffectiveItem),
    hooks: dto.hooks.map(mapEffectiveItem),
    workflows: dto.workflows.map(mapEffectiveItem),
    profiles: dto.profiles.map(mapEffectiveItem),
    cacheRegistries: dto.cache_registries,
    cacheBytes: dto.cache_bytes ?? 0,
    lockfile: dto.lockfile,
  };
}
