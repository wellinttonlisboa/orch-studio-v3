import type { CardGitDiff } from "@/domain/cardGit/cardGitDiff";
import type { CardGitDiffDto } from "@/infrastructure/generated/bindings";

/** Maps one card git diff contract to the domain diff. */
export function mapCardGitDiff(dto: CardGitDiffDto): CardGitDiff {
  return {
    path: dto.path,
    patch: dto.patch,
    oldContents: dto.old_contents,
    newContents: dto.new_contents,
  };
}
