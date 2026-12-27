import type { CardStage } from "@/domain/board/cardStage";
import type { CardChanges, OutgoingFile } from "@/domain/mergeRequest/cardChanges";
import type {
  MergeRequest,
  MergeRequestPage,
  MergeRequestState,
  MergeRequestSummary,
  PipelineState,
} from "@/domain/mergeRequest/mergeRequest";
import type { FileDiff, HunkLine, MergeRequestCode } from "@/domain/mergeRequest/mergeRequestCode";
import type { ProjectHost } from "@/domain/mergeRequest/projectHost";
import type {
  CardChangesDto,
  FileDiffDto,
  MergeRequestCodeDto,
  MergeRequestDto,
  MergeRequestPageDto,
  MergeRequestSummaryDto,
  ProjectHostDto,
} from "@/infrastructure/generated/bindings";

export function mapProjectHost(dto: ProjectHostDto): ProjectHost {
  return {
    address: dto.address,
    name: dto.host,
    encrypted: dto.encrypted,
    path: dto.path,
    remote: dto.remote,
    signIn: dto.sign_in as ProjectHost["signIn"],
    person: dto.person ?? null,
    problem: dto.problem ? { code: dto.problem, subject: dto.problem_subject ?? "" } : null,
    hasCli: dto.has_cli,
  };
}

export function mapMergeRequestSummary(dto: MergeRequestSummaryDto): MergeRequestSummary {
  return {
    number: dto.number,
    title: dto.title,
    draft: dto.draft,
    state: dto.state as MergeRequestState,
    sourceBranch: dto.source_branch,
    targetBranch: dto.target_branch,
    author: dto.author ?? null,
    pipeline: (dto.pipeline ?? null) as PipelineState | null,
    approvals: { given: dto.approvals_given, left: dto.approvals_left ?? null },
    openThreads: dto.open_threads,
    conflicts: dto.conflicts,
    updatedAtUnixMs: dto.updated_at_unix_ms ?? 0,
    page: dto.page,
    card: dto.card ? { ...dto.card, stage: dto.card.stage as CardStage } : null,
  };
}

export function mapMergeRequestPage(dto: MergeRequestPageDto): MergeRequestPage {
  return {
    mergeRequests: dto.merge_requests.map(mapMergeRequestSummary),
    next: dto.next ?? null,
    counts: { open: dto.open, mine: dto.mine, toReview: dto.to_review },
  };
}

export function mapMergeRequest(dto: MergeRequestDto): MergeRequest {
  return {
    ...mapMergeRequestSummary(dto.summary),
    description: dto.description,
    pipelineFinishedAtUnixMs: dto.pipeline_finished_at_unix_ms ?? null,
    failedJobs: dto.failed_jobs,
    reviewers: dto.reviewers,
    added: dto.added,
    removed: dto.removed,
  };
}

export function mapCardChanges(dto: CardChangesDto): CardChanges {
  return {
    sourceBranch: dto.source_branch,
    targetBranch: dto.target_branch,
    commits: dto.commits ?? null,
    commitsToSend: dto.commits_to_send,
    commitsToBring: dto.commits_to_bring,
    files: dto.files.map(({ path, kind, added, removed, may_have_secret }) => ({
      path,
      kind: kind as OutgoingFile["kind"],
      added,
      removed,
      mayHaveSecret: may_have_secret,
    })),
  };
}

export function mapFileDiff(file: FileDiffDto): FileDiff {
  return {
    path: file.path,
    previousPath: file.previous_path ?? null,
    added: file.added,
    removed: file.removed,
    leftOut: file.left_out,
    hunks: file.hunks.map((lines) =>
      lines.map((line) => ({
        kind: line.kind as HunkLine["kind"],
        oldNumber: line.old_number ?? null,
        newNumber: line.new_number ?? null,
        text: line.text,
      })),
    ),
  };
}

export function mapMergeRequestCode(dto: MergeRequestCodeDto): MergeRequestCode {
  return {
    files: dto.files.map(mapFileDiff),
    commits: dto.commits.map((own) => ({
      shortId: own.short_id,
      title: own.title,
      author: own.author,
    })),
    threads: dto.threads.map((own) => ({
      id: own.id,
      waits: own.waits,
      resolved: own.resolved,
      place: own.place
        ? {
            path: own.place.path,
            oldLine: own.place.old_line ?? null,
            newLine: own.place.new_line ?? null,
          }
        : null,
      notes: own.notes.map((note) => ({
        author: note.author,
        text: note.text,
        writtenAtUnixMs: note.written_at_unix_ms ?? 0,
      })),
    })),
    activity: dto.activity.map((own) => ({
      author: own.author,
      text: own.text,
      atUnixMs: own.at_unix_ms ?? 0,
    })),
    cut: dto.cut,
  };
}
