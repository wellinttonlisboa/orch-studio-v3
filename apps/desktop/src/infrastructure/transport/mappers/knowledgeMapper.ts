import type { AdrWriteInput, RuleWriteInput } from "@/application/ports/knowledgeGateway";
import type { Adr } from "@/domain/knowledge/adr";
import { parseAdrStatus } from "@/domain/knowledge/adrStatus";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import type { Memory, MemoryKind, MemoryOwner, MemoryPlace } from "@/domain/knowledge/memory";
import type { MemoryProposal } from "@/domain/knowledge/memoryProposal";
import type { LearnMode, MemorySettings } from "@/domain/knowledge/memorySettings";
import type { ProjectRule } from "@/domain/knowledge/rule";
import { parseRuleScope } from "@/domain/knowledge/ruleScope";
import { parseRuleSeverity } from "@/domain/knowledge/ruleSeverity";
import type {
  LocalModel,
  SubjectReader,
  SubjectReading,
  SubjectService,
} from "@/domain/knowledge/subjectReading";
import type { UnansweredSearch } from "@/domain/knowledge/unansweredSearch";
import type {
  AdrDto,
  FoundKnowledgeDto,
  MemoryDto,
  MemoryOriginDto,
  MemoryProposalDto,
  MemorySettingsDto,
  RecalledPieceDto,
  RuleDto,
  SubjectReadingDto,
  UnansweredSearchDto,
  UpdateAdrInputDto,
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

function mapMemoryPlace(dto: MemoryOriginDto): MemoryPlace {
  return {
    ownerKind: dto.owner_kind as MemoryPlace["ownerKind"],
    ownerId: dto.owner_id,
    title: dto.title ?? null,
  };
}

export function mapMemoryProposal(dto: MemoryProposalDto): MemoryProposal {
  return {
    id: dto.id,
    kind: dto.kind as MemoryKind,
    text: dto.text,
    origin: mapMemoryPlace(dto.origin),
    replaces: dto.replaces ?? null,
    createdAtUnixMs: unixMs(dto.created_at_unix_ms),
  };
}

export function mapMemory(dto: MemoryDto): Memory {
  return {
    id: dto.id,
    owner: dto.owner as MemoryOwner,
    kind: dto.kind as MemoryKind,
    text: dto.text,
    createdAtUnixMs: unixMs(dto.created_at_unix_ms),
    updatedAtUnixMs: unixMs(dto.updated_at_unix_ms),
    times: dto.times,
    origin: dto.origin ? mapMemoryPlace(dto.origin) : null,
    uses: dto.uses.map((own) => ({
      ...mapMemoryPlace(own),
      lastAtUnixMs: unixMs(own.last_at_unix_ms),
    })),
  };
}

export function mapKnownPiece(dto: FoundKnowledgeDto | RecalledPieceDto): KnownPiece {
  return {
    source: dto.source as KnownPiece["source"],
    place: dto.place,
    heading: dto.heading,
    kind: (dto.kind ?? null) as MemoryKind | null,
    text: dto.text,
  };
}

export function mapMemorySettings(dto: MemorySettingsDto): MemorySettings {
  const { remember, learn, subjects } = dto.own;
  return {
    own: {
      remember: remember ?? null,
      learn: (learn ?? null) as LearnMode | null,
      subjects: (subjects ?? null) as SubjectReader | null,
      subjectsCli: dto.own.subjects_cli ?? null,
    },
    remembers: dto.remembers,
    learns: dto.learns as LearnMode,
    readsSubjects: dto.reads_subjects as SubjectReader,
    subjectsCli: dto.subjects_cli ?? null,
  };
}

export function mapSubjectReading(dto: SubjectReadingDto): SubjectReading {
  const { model } = dto;
  return {
    reader: dto.reader as SubjectReader,
    read: dto.read,
    parts: dto.parts,
    trouble: dto.trouble ?? null,
    model: {
      state: model.state as LocalModel["state"],
      doneBytes: model.done_bytes ?? 0,
      bytes: model.bytes ?? 0,
      failure: model.failure ?? null,
    },
    keys: dto.keys as SubjectService[],
  };
}

export function mapUnansweredSearch(dto: UnansweredSearchDto): UnansweredSearch {
  return {
    text: dto.text,
    origin: mapMemoryPlace(dto.origin),
    times: dto.times,
    lastAtUnixMs: unixMs(dto.last_at_unix_ms),
  };
}
