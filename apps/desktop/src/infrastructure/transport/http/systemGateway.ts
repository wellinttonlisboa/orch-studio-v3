import type { SystemGateway, TransportKind } from "@/application/ports/systemGateway";
import type {
  ClosingDto,
  SystemHealthDto,
  TerminalCommandDto,
  TerminalCommandNameDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJsonBody,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapSystemHealth,
  mapTerminalCommand,
} from "@/infrastructure/transport/mappers/systemMapper";

export function createHttpSystemGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SystemGateway {
  const command = apiUrl("/api/system/command", baseUrl);
  return {
    kind,
    async getSystemHealth() {
      const dto = await getJson<SystemHealthDto>(apiUrl("/api/health", baseUrl));
      return mapSystemHealth(dto);
    },
    async setClosing(near) {
      const body: ClosingDto = { near };
      await putJson(apiUrl("/api/system/closing", baseUrl), body);
    },
    async getTerminalCommand() {
      return mapTerminalCommand(await getJson<TerminalCommandDto>(command));
    },
    async installTerminalCommand(name) {
      const body: TerminalCommandNameDto = { name };
      return mapTerminalCommand(await postJson<TerminalCommandDto>(command, body));
    },
    async removeTerminalCommand() {
      return mapTerminalCommand(await deleteJsonBody<TerminalCommandDto>(command));
    },
  };
}
