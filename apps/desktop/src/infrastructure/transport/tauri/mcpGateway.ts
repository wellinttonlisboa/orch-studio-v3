import type { McpGateway } from "@/application/ports/mcpGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapMcpProbeResult,
  mapMcpRagExposure,
  mapMcpServer,
  toMcpRagExposureDto,
  toMcpServerInput,
  toMcpTransportDto,
} from "@/infrastructure/transport/mappers/mcpMapper";

export function createTauriMcpGateway(kind: TransportKind): McpGateway {
  return {
    kind,
    async listMcpServers(projectId) {
      const dtos = await commands.listMcpServers(projectId);
      return dtos.map(mapMcpServer);
    },
    async addMcpServer(projectId, input) {
      const dto = await commands.addMcpServer(projectId, toMcpServerInput(input));
      return mapMcpServer(dto);
    },
    async updateMcpServer(projectId, serverId, input) {
      const dto = await commands.updateMcpServer(projectId, serverId, toMcpServerInput(input));
      return mapMcpServer(dto);
    },
    async deleteMcpServer(projectId, serverId) {
      await commands.deleteMcpServer(projectId, serverId);
    },
    async probeMcpServer(transport) {
      const dto = await commands.probeMcpServer(toMcpTransportDto(transport));
      return mapMcpProbeResult(dto);
    },
    async getMcpRagExposure(projectId) {
      const dto = await commands.getMcpRagExposure(projectId);
      return mapMcpRagExposure(dto);
    },
    async setMcpRagExposure(projectId, exposure) {
      const dto = await commands.setMcpRagExposure(projectId, toMcpRagExposureDto(exposure));
      return mapMcpRagExposure(dto);
    },
  };
}
