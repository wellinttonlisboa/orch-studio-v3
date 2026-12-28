import type { TransportKind } from "@/application/ports/systemGateway";
import type { Adr } from "@/domain/knowledge/adr";
import type { AdrStatus } from "@/domain/knowledge/adrStatus";
import type { DocumentSources } from "@/domain/knowledge/documentSources";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import type { Memory, MemoryDraft, MemoryWords } from "@/domain/knowledge/memory";
import type { MemoryProposal } from "@/domain/knowledge/memoryProposal";
import type { MemoryChoices, MemorySettings } from "@/domain/knowledge/memorySettings";
import type { ProjectRule } from "@/domain/knowledge/rule";
import type { RuleScope } from "@/domain/knowledge/ruleScope";
import type { RuleSeverity } from "@/domain/knowledge/ruleSeverity";
import type { SubjectReading } from "@/domain/knowledge/subjectReading";
import type { UnansweredSearch } from "@/domain/knowledge/unansweredSearch";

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

/** Port for project knowledge (memories, documents, ADRs, rules). */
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
  listMemories(projectId: string): Promise<Memory[]>;
  createMemory(projectId: string, memory: MemoryDraft): Promise<Memory>;
  updateMemory(projectId: string, memoryId: string, memory: MemoryDraft): Promise<void>;
  deleteMemory(projectId: string, memoryId: string): Promise<void>;
  /** What agents learned and waits for a person. */
  listProposals(projectId: string): Promise<MemoryProposal[]>;
  keepProposal(projectId: string, id: string): Promise<void>;
  discardProposal(projectId: string, id: string): Promise<void>;
  correctProposal(projectId: string, id: string, words: MemoryWords): Promise<void>;
  /** Finds words in the memories, the decisions and the documents. */
  search(projectId: string, text: string): Promise<KnownPiece[]>;
  documentSources(projectId: string): Promise<DocumentSources>;
  saveDocumentSources(projectId: string, paths: string[]): Promise<DocumentSources>;
  /** Without a project, the general level. */
  memorySettings(projectId: string | null): Promise<MemorySettings>;
  saveMemorySettings(projectId: string | null, choices: MemoryChoices): Promise<MemorySettings>;
  /** How the reading of subjects goes in a project or, with null, in general. */
  subjectReading(projectId: string | null): Promise<SubjectReading>;
  /** Begins to bring the model of this computer. */
  fetchModel(): Promise<void>;
  removeModel(): Promise<void>;
  /** Tries again at once, after something changed. */
  readAgain(): Promise<void>;
  /** What agents looked for and nobody wrote, the latest first. */
  listUnanswered(projectId: string): Promise<UnansweredSearch[]>;
  forgetUnanswered(projectId: string, text: string): Promise<void>;
}
