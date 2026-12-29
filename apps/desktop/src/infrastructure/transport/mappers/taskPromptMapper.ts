import type { TaskPrompt, TaskPromptPart } from "@/domain/board/taskPrompt";
import type { TaskPromptDto } from "@/infrastructure/generated/bindings";

export function mapTaskPrompt(dto: TaskPromptDto): TaskPrompt {
  return {
    id: dto.id,
    title: dto.title,
    phase: dto.phase ?? null,
    parallel: dto.parallel,
    checked: dto.checked,
    lineIndex: dto.line_index,
    parts: dto.parts.map((own) => ({ ...own, kind: own.kind as TaskPromptPart["kind"] })),
    guidance: dto.guidance,
  };
}
