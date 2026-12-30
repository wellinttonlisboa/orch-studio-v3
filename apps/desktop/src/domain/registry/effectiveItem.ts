import type { ItemKind } from "@/domain/registry/itemKind";
import type { ItemOrigin } from "@/domain/registry/registryLayer";

/** How an effective item was chosen. */
export type ItemResolutionKind = "inherited" | "overrides" | "pinned";

/** One resolved item of the Registry page. */
export interface EffectiveItem {
  kind: ItemKind;
  slug: string;
  description: string;
  version: string;
  origin: ItemOrigin;
  resolution: ItemResolutionKind;
  overridesOrigin: ItemOrigin | null;
  overridesVersion: string | null;
  pinnedCommit: string | null;
  pinned: boolean;
  localOverride: boolean;
}
