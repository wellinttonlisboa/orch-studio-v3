import type { ItemKind } from "@/domain/registry/itemKind";
import type { ItemOrigin, RegistryLayer } from "@/domain/registry/registryLayer";

/** Incoming commit of a sync preview. */
export interface IncomingCommit {
  sha: string;
  shaShort: string;
  layer: RegistryLayer;
  summary: string;
  author: string;
  committedAtUnixMs: number;
}

/** Added, changed, or removed. */
export type ChangeKind = "added" | "changed" | "removed";

/** One item change of a sync preview. */
export interface SyncChange {
  kind: ItemKind;
  slug: string;
  origin: ItemOrigin;
  change: ChangeKind;
  fromVersion: string | null;
  toVersion: string | null;
  localOverridePreserved: boolean;
}

/** Executable change that needs approval. */
export interface ExecutableChange {
  slug: string;
  layer: RegistryLayer;
  before: string | null;
  after: string;
  hash: string;
  isNew: boolean;
}

/** Sync preview shown in the review sheet. */
export interface SyncPreview {
  fetchedAtUnixMs: number;
  registriesWithUpdates: number;
  upToDateLayers: RegistryLayer[];
  incomingCommits: IncomingCommit[];
  changes: SyncChange[];
  executableChanges: ExecutableChange[];
  lockfileCurrent: string;
  lockfileProposed: string;
}
