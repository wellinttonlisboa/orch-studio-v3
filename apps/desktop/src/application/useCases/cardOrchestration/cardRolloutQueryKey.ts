import type { TransportKind } from "@/application/ports/systemGateway";

export function cardRolloutQueryKey(
  projectId: string,
  cardId: string,
  kind?: TransportKind,
): (string | undefined)[] {
  return ["cardOrchestration", "rollout", projectId, cardId, kind];
}
