import type { RegistryLayer } from "@/domain/registry/registryLayer";
import type { RegistryStatus } from "@/domain/registry/registryStatus";

/** One git registry configured on this machine. */
export interface Registry {
  id: string;
  name: string;
  url: string;
  displayUrl: string;
  gitRef: string;
  refIsTag: boolean;
  layer: RegistryLayer;
  commit: string | null;
  commitShort: string | null;
  lastSyncUnixMs: number | null;
  status: RegistryStatus;
  errorCode: string | null;
}
