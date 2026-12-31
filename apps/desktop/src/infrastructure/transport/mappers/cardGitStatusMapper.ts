import { parseCardGitArea } from "@/domain/cardGit/cardGitArea";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";
import type { CardGitStatusDto } from "@/infrastructure/generated/bindings";

/** Maps the card git status contract to the domain snapshot. */
export function mapCardGitStatus(dto: CardGitStatusDto): CardGitStatus {
  return {
    cardId: dto.card_id,
    humanId: dto.human_id,
    branch: dto.branch,
    base: dto.base,
    path: dto.path,
    ahead: dto.ahead,
    behind: dto.behind,
    additions: dto.additions,
    deletions: dto.deletions,
    files: dto.files.map((file) => ({
      path: file.path,
      area: parseCardGitArea(file.area),
      additions: file.additions,
      deletions: file.deletions,
    })),
    commits: dto.commits.map((commit) => ({
      sha: commit.sha,
      subject: commit.subject,
      author: commit.author,
    })),
    pullRequest: dto.pull_request
      ? {
          number: dto.pull_request.number,
          title: dto.pull_request.title,
          body: dto.pull_request.body,
          url: dto.pull_request.url,
          draft: dto.pull_request.draft,
          checks: dto.pull_request.checks,
          base: dto.pull_request.base,
        }
      : null,
  };
}
