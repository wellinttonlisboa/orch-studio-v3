import type { AgentCapabilities } from "@/domain/agent/capabilities";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import type { Board } from "@/domain/board/board";
import type { BoardCard } from "@/domain/board/card";
import { parseCardStatus } from "@/domain/board/cardStatus";
import type { GitChangedFile, GitFileChangeKind, GitStatus } from "@/domain/git/gitStatus";
import type { Project } from "@/domain/project/project";
import type { SystemHealth } from "@/domain/system/health";
import type { TerminalSession } from "@/domain/terminal/terminalSession";
import type {
  AgentCapabilitiesDto,
  BoardDto,
  CardDto,
  DetectedAgentDto_Serialize,
  GitChangedFileDto,
  GitStatusDto,
  ProjectDto,
  SystemHealthDto,
  TerminalSessionDto,
} from "@/infrastructure/generated/bindings";

export function mapSystemHealth(dto: SystemHealthDto): SystemHealth {
  return {
    version: dto.version,
    status: dto.status,
    checkedAt: dto.checked_at,
  };
}

export function mapAgentCapabilities(dto: AgentCapabilitiesDto): AgentCapabilities {
  return {
    hooks: dto.hooks,
    tokenStream: dto.token_stream,
    terminal: dto.terminal,
    ruleSync: dto.rule_sync,
    mcp: dto.mcp,
    headless: dto.headless,
  };
}

export function mapDetectedAgent(dto: DetectedAgentDto_Serialize): DetectedAgent {
  return {
    kind: dto.kind,
    displayName: dto.display_name,
    executablePath: dto.executable_path,
    version: dto.version,
    installed: dto.installed,
    capabilities: mapAgentCapabilities(dto.capabilities),
  };
}

export function mapProject(dto: ProjectDto): Project {
  return {
    id: dto.id,
    displayName: dto.display_name,
    path: dto.path,
  };
}

function mapGitFileKind(raw: string): GitFileChangeKind {
  if (
    raw === "untracked" ||
    raw === "modified" ||
    raw === "staged" ||
    raw === "staged_modified" ||
    raw === "deleted"
  ) {
    return raw;
  }
  return "modified";
}

export function mapGitChangedFile(dto: GitChangedFileDto): GitChangedFile {
  return {
    path: dto.path,
    kind: mapGitFileKind(dto.kind),
  };
}

export function mapGitStatus(dto: GitStatusDto): GitStatus {
  return {
    branch: dto.branch,
    isClean: dto.is_clean,
    ahead: dto.ahead,
    behind: dto.behind,
    files: dto.files.map(mapGitChangedFile),
  };
}

export function mapBoardCard(dto: CardDto): BoardCard {
  const status = parseCardStatus(dto.status);
  if (!status) {
    throw new Error(`Unknown card status: ${dto.status}`);
  }
  return {
    id: dto.id,
    title: dto.title,
    status,
  };
}

export function mapBoard(dto: BoardDto): Board {
  return {
    projectId: dto.project_id,
    cards: dto.cards.map(mapBoardCard),
  };
}

export function mapTerminalSession(dto: TerminalSessionDto): TerminalSession {
  return {
    id: dto.id,
    agentSlug: dto.agent_slug,
    state: dto.state,
  };
}
