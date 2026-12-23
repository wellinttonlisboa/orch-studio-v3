import type {
  AdrWriteInput,
  MemoryWriteInput,
  RuleWriteInput,
} from "@/application/ports/knowledgeGateway";
import type { Adr } from "@/domain/knowledge/adr";
import { parseAdrStatus } from "@/domain/knowledge/adrStatus";
import type { ProjectMemory } from "@/domain/knowledge/memory";
import type { ProjectRule } from "@/domain/knowledge/rule";
import { parseRuleScope } from "@/domain/knowledge/ruleScope";
import { parseRuleSeverity } from "@/domain/knowledge/ruleSeverity";
import type {
  AdrDto,
  MemoryDto,
  RuleDto,
  UpdateAdrInputDto,
  UpdateMemoryInputDto,
  UpdateRuleInputDto,
} from "@/infrastructure/generated/bindings";

export function toUpdateAdrInput(input: AdrWriteInput): UpdateAdrInputDto {
  return {
    title: input.title,
    context: input.context,
    decision: input.decision,
    consequences: input.consequences,
    status: input.status ?? null,
  };
}

export function toUpdateRuleInput(input: RuleWriteInput): UpdateRuleInputDto {
  return {
    name: input.name,
    description: input.description,
    severity: input.severity,
    scope: input.scope,
    pattern: input.pattern,
  };
}

export function toUpdateMemoryInput(input: MemoryWriteInput): UpdateMemoryInputDto {
  return {
    title: input.title,
    content: input.content,
    tags: input.tags,
    source: input.source,
    kind: input.kind,
  };
}

function unixMs(value: number | null | undefined): number {
  return value ?? 0;
}

export function mapAdr(dto: AdrDto): Adr {
  const status = parseAdrStatus(dto.status);
  if (!status) {
    throw new Error(`Unknown ADR status: ${dto.status}`);
  }
  return {
    id: dto.id,
    title: dto.title,
    context: dto.context,
    decision: dto.decision,
    consequences: dto.consequences,
    status,
    createdAtUnixMs: unixMs(dto.created_at_unix_ms),
    updatedAtUnixMs: unixMs(dto.updated_at_unix_ms),
  };
}

export function mapRule(dto: RuleDto): ProjectRule {
  const severity = parseRuleSeverity(dto.severity);
  const scope = parseRuleScope(dto.scope);
  if (!severity || !scope) {
    throw new Error(`Invalid rule dto: severity=${dto.severity} scope=${dto.scope}`);
  }
  return {
    id: dto.id,
    name: dto.name,
    description: dto.description,
    severity,
    scope,
    pattern: dto.pattern,
    createdAtUnixMs: unixMs(dto.created_at_unix_ms),
    updatedAtUnixMs: unixMs(dto.updated_at_unix_ms),
  };
}

export function mapMemory(dto: MemoryDto): ProjectMemory {
  return {
    id: dto.id,
    title: dto.title,
    content: dto.content,
    tags: dto.tags,
    source: dto.source,
    kind: dto.kind,
    createdAtUnixMs: unixMs(dto.created_at_unix_ms),
    updatedAtUnixMs: unixMs(dto.updated_at_unix_ms),
  };
}
