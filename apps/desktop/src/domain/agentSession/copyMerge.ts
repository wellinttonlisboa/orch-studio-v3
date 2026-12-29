import type { FileChange } from "@/domain/agentRun/agentRun";

/** Lines that the project and the conversation changed, each in its way. */
export type MergeConflict = {
  /** Another one when a side changes. */
  id: string;
  /** The first of its lines in the project. */
  line: number;
  above: string;
  /** How they were when the copy was made. */
  before: string;
  project: string;
  conversation: string;
  below: string;
};

/** A file where one of the sides stays whole. The size is null on the side that deleted it. */
export type WholeConflict = {
  id: string;
  projectBytes: number | null;
  conversationBytes: number | null;
};

export type ConflictedFile = {
  path: string;
  lines: MergeConflict[];
  whole: WholeConflict | null;
};

export type MergeAnswer =
  | { type: "project" }
  | { type: "conversation" }
  /** First the lines of the project. */
  | { type: "both" }
  | { type: "text"; text: string }
  /** As the agent proposed. */
  | { type: "proposed" };

export type MergeChoice = { id: string; answer: MergeAnswer | null };

export type MergeProposal = { id: string; answer: MergeAnswer; why: string };

/** What was decided and proposed until now. */
export type MergeWork = {
  asked: string[];
  proposals: MergeProposal[];
  choices: MergeChoice[];
};

/** What comes to the project by itself, what does not, and what was decided about it. */
export type CopyMerge = {
  alone: FileChange[];
  conflicts: ConflictedFile[];
  work: MergeWork;
};

export function conflictIds(file: ConflictedFile): string[] {
  return file.whole ? [file.whole.id] : file.lines.map((own) => own.id);
}

/** Where a conflict stands, with what was said about it. */
export type ConflictStanding = {
  answer: MergeAnswer | null;
  proposal: MergeProposal | null;
  /** The agent was asked and has no proposal. While it works, it may still have one. */
  asked: boolean;
};

export function standingOf(work: MergeWork, id: string): ConflictStanding {
  return {
    answer: work.choices.find((own) => own.id === id)?.answer ?? null,
    proposal: work.proposals.find((own) => own.id === id) ?? null,
    asked: work.asked.includes(id),
  };
}

/** How many of the conflicts of these files were decided. */
export function decidedOf(files: ConflictedFile[], work: MergeWork) {
  const ids = files.flatMap(conflictIds);
  return { all: ids.length, decided: ids.filter((id) => standingOf(work, id).answer).length };
}

/** Conflicts that wait for the person to look at what the agent proposed. */
export function toCheck({ conflicts, work }: CopyMerge): string[] {
  return conflicts.flatMap(conflictIds).filter((id) => {
    const { answer, proposal } = standingOf(work, id);
    return !answer && proposal;
  });
}

/** Whether something was decided about lines that changed again in the meantime. */
export function changedMeanwhile({ conflicts, work }: CopyMerge): boolean {
  const now = conflicts.flatMap(conflictIds);
  const isGone = (own: { id: string }) => !now.includes(own.id);
  return work.choices.some(isGone) && now.some((id) => !standingOf(work, id).answer);
}

/** The lines that stay with an answer. */
export function linesOf(
  conflict: MergeConflict,
  answer: MergeAnswer,
  proposal: MergeProposal | null,
): string {
  switch (answer.type) {
    case "project":
      return conflict.project;
    case "conversation":
      return conflict.conversation;
    case "both":
      return wholeLines(conflict.project) + conflict.conversation;
    case "text":
      return answer.text;
    case "proposed":
      return proposal && proposal.answer.type !== "proposed"
        ? linesOf(conflict, proposal.answer, null)
        : "";
  }
}

function wholeLines(text: string): string {
  return text === "" || text.endsWith("\n") ? text : `${text}\n`;
}
