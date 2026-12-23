import type { GitChangedFile, GitFileChangeKind, GitStatus } from "@/domain/git/gitStatus";
import type { GitChangedFileDto, GitStatusDto } from "@/infrastructure/generated/bindings";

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
    branch: dto.branch ?? null,
    isClean: dto.is_clean,
    ahead: dto.ahead,
    behind: dto.behind,
    files: dto.files.map(mapGitChangedFile),
  };
}
