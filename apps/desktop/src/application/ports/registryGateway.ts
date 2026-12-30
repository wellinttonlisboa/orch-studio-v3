import type { TransportKind } from "@/application/ports/systemGateway";
import type { ItemKind } from "@/domain/registry/itemKind";
import type { Registry } from "@/domain/registry/registry";
import type { RegistryLayer } from "@/domain/registry/registryLayer";
import type { RegistryOverview } from "@/domain/registry/registryOverview";
import type { SyncPreview } from "@/domain/registry/syncPreview";

/** Port for git registries, sync, pins, overrides, trust, and materialize. */
export interface RegistryGateway {
  readonly kind: TransportKind;
  listRegistries(): Promise<Registry[]>;
  addRegistry(input: {
    name?: string;
    url: string;
    gitRef: string;
    layer: RegistryLayer;
    projectId?: string;
  }): Promise<Registry>;
  removeRegistry(id: string): Promise<void>;
  overview(projectId: string): Promise<RegistryOverview>;
  previewSync(projectId: string): Promise<SyncPreview>;
  applySync(
    projectId: string,
    input: { keepPinned: boolean; approveExecutables: boolean },
  ): Promise<RegistryOverview>;
  pinItem(projectId: string, kind: ItemKind, slug: string): Promise<RegistryOverview>;
  overrideItem(
    projectId: string,
    kind: ItemKind,
    slug: string,
    body?: string,
  ): Promise<RegistryOverview>;
  trustExecutables(projectId: string, hashes: string[]): Promise<void>;
  materialize(projectId: string): Promise<RegistryOverview>;
}
