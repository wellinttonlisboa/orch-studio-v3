import type { RegistryLayer } from "@/domain/registry/registryLayer";

const LOCK_ID: Record<RegistryLayer, string> = {
  organization: "org",
  user: "user",
  workspace: "workspace",
};

/** Short commit of a layer in a registry lockfile, if present. */
export function lockCommitSha(lockfile: string, layer: RegistryLayer): string | null {
  const blocks = lockfile.split("[[registries]]");
  for (const block of blocks) {
    if (!block.includes(`layer = "${LOCK_ID[layer]}"`)) {
      continue;
    }
    const match = block.match(/commit = "([0-9a-f]+)"/);
    const sha = match?.[1];
    return sha ? sha.slice(0, 7) : null;
  }
  return null;
}
