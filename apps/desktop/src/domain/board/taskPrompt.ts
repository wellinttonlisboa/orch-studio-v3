export type TaskPromptPartKind = "task" | "requirements" | "approach" | "done_when";

/** Excerpt of a document that matters for a task. */
export type TaskPromptPart = {
  kind: TaskPromptPartKind;
  document: string;
  /** Where in the document. */
  references: string[];
  text: string;
};

/** A task and what the agent is told about it. */
export type TaskPrompt = {
  /** Such as `T004`. */
  id: string;
  title: string;
  phase: string | null;
  /** Whether it may be done along with others. */
  parallel: boolean;
  checked: boolean;
  lineIndex: number;
  parts: TaskPromptPart[];
  /** What a person wrote for it. */
  guidance: string;
};

export type TaskPhase = { name: string | null; tasks: TaskPrompt[] };

/** The tasks in the phases they were written in. */
export function taskPhases(tasks: readonly TaskPrompt[]): TaskPhase[] {
  const phases: TaskPhase[] = [];
  for (const task of tasks) {
    const last = phases.at(-1);
    if (last && last.name === task.phase) {
      last.tasks.push(task);
    } else {
      phases.push({ name: task.phase, tasks: [task] });
    }
  }
  return phases;
}
