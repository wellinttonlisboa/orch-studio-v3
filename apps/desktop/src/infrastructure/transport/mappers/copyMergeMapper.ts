import type { CopyMerge, MergeWork } from "@/domain/agentSession/copyMerge";
import type { CopyMergeDto, MergeWorkDto } from "@/infrastructure/generated/bindings";
import { mapFileChange } from "@/infrastructure/transport/mappers/agentRunMapper";

export function mapMergeWork(dto: MergeWorkDto): MergeWork {
  const choices = dto.choices.map(({ id, answer }) => ({ id, answer: answer ?? null }));
  return { asked: dto.asked, proposals: dto.proposals, choices };
}

export function mapCopyMerge(dto: CopyMergeDto): CopyMerge {
  return {
    alone: dto.alone.map(mapFileChange),
    conflicts: dto.conflicts.map(({ path, lines, whole }) => ({
      path,
      lines,
      whole: whole
        ? {
            id: whole.id,
            projectBytes: whole.project_bytes ?? null,
            conversationBytes: whole.conversation_bytes ?? null,
          }
        : null,
    })),
    work: mapMergeWork(dto.work),
  };
}
