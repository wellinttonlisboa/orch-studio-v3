import type { SystemGateway, TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapSystemHealth } from "@/infrastructure/transport/mappers/systemMapper";

export function createTauriSystemGateway(kind: TransportKind): SystemGateway {
  return {
    kind,
    async getSystemHealth() {
      return mapSystemHealth(await commands.getSystemHealth());
    },
  };
}
