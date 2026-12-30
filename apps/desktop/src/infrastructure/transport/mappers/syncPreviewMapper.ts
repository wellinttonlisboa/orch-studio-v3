import type { ItemKind } from "@/domain/registry/itemKind";
import type { ItemOrigin, RegistryLayer } from "@/domain/registry/registryLayer";
import type {
  ChangeKind,
  ExecutableChange,
  IncomingCommit,
  SyncChange,
  SyncPreview,
} from "@/domain/registry/syncPreview";
import type { SyncPreviewDto } from "@/infrastructure/generated/bindings";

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

function asChange(value: string): ChangeKind {
  if (value === "added" || value === "removed") {
    return value;
  }
  return "changed";
}

export function mapSyncPreview(dto: SyncPreviewDto): SyncPreview {
  const incomingCommits: IncomingCommit[] = dto.incoming_commits.map((commit) => ({
    sha: commit.sha,
    shaShort: commit.sha_short,
    layer: asLayer(commit.layer),
    summary: commit.summary,
    author: commit.author,
    committedAtUnixMs: commit.committed_at_unix_ms ?? 0,
  }));
  const changes: SyncChange[] = dto.changes.map((change) => ({
    kind: asKind(change.kind),
    slug: change.slug,
    origin: asOrigin(change.origin),
    change: asChange(change.change),
    fromVersion: change.from_version ?? null,
    toVersion: change.to_version ?? null,
    localOverridePreserved: change.local_override_preserved,
  }));
  const executableChanges: ExecutableChange[] = dto.executable_changes.map((change) => ({
    slug: change.slug,
    layer: asLayer(change.layer),
    before: change.before ?? null,
    after: change.after,
    hash: change.hash,
    isNew: change.is_new,
  }));
  return {
    fetchedAtUnixMs: dto.fetched_at_unix_ms ?? 0,
    registriesWithUpdates: dto.registries_with_updates,
    upToDateLayers: dto.up_to_date_layers.map(asLayer),
    incomingCommits,
    changes,
    executableChanges,
    lockfileCurrent: dto.lockfile.current,
    lockfileProposed: dto.lockfile.proposed,
  };
}
