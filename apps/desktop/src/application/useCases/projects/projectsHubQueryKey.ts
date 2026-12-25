import type { TransportKind } from "@/application/ports/systemGateway";

export function projectsHubQueryKey(kind: TransportKind) {
  return ["projects", "hub", kind] as const;
}

export function projectsListQueryKey(kind: TransportKind) {
  return ["projects", kind] as const;
}
