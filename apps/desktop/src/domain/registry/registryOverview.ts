import type { EffectiveItem } from "@/domain/registry/effectiveItem";
import type { Registry } from "@/domain/registry/registry";

/** Registry page payload. */
export interface RegistryOverview {
  registries: Registry[];
  skills: EffectiveItem[];
  rules: EffectiveItem[];
  hooks: EffectiveItem[];
  workflows: EffectiveItem[];
  profiles: EffectiveItem[];
  cacheRegistries: number;
  cacheBytes: number;
  lockfile: string;
}
