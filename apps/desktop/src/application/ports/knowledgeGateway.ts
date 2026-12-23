import type { TransportKind } from "@/application/ports/systemGateway";
import type { Adr } from "@/domain/knowledge/adr";
import type { AdrStatus } from "@/domain/knowledge/adrStatus";
import type { ProjectMemory } from "@/domain/knowledge/memory";
import type { ProjectRule } from "@/domain/knowledge/rule";
import type { RuleScope } from "@/domain/knowledge/ruleScope";
import type { RuleSeverity } from "@/domain/knowledge/ruleSeverity";

export interface AdrWriteInput {
  title: string;
  context: string;
  decision: string;
  consequences: string;
  status?: AdrStatus;
}

export interface RuleWriteInput {
  name: string;
  description: string;
  severity: RuleSeverity;
  scope: RuleScope;
  pattern: string;
}

export interface MemoryWriteInput {
  title: string;
  content: string;
  tags: string[];
  source: string;
  kind: string;
}

/** Port for project knowledge (ADRs, rules, memories). */
export interface KnowledgeGateway {
  readonly kind: TransportKind;
  listAdrs(projectId: string): Promise<Adr[]>;
  createAdr(projectId: string, input: AdrWriteInput): Promise<Adr>;
  updateAdr(projectId: string, adrId: string, input: AdrWriteInput): Promise<void>;
  deleteAdr(projectId: string, adrId: string): Promise<void>;
  listRules(projectId: string): Promise<ProjectRule[]>;
  createRule(projectId: string, input: RuleWriteInput): Promise<ProjectRule>;
  updateRule(projectId: string, ruleId: string, input: RuleWriteInput): Promise<void>;
  deleteRule(projectId: string, ruleId: string): Promise<void>;
  listMemories(projectId: string, tag?: string): Promise<ProjectMemory[]>;
  createMemory(projectId: string, input: MemoryWriteInput): Promise<ProjectMemory>;
  updateMemory(projectId: string, memoryId: string, input: MemoryWriteInput): Promise<void>;
  deleteMemory(projectId: string, memoryId: string): Promise<void>;
}
