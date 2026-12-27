import type { CardStage } from "@/domain/board/cardStage";
import type { CardType } from "@/domain/board/cardType";
import type { CardIssue } from "@/domain/issue/cardIssue";
import type { Issue, IssueComment, IssuePage, IssueSummary } from "@/domain/issue/issue";
import type { IssueSource, IssueSourceChoice } from "@/domain/issue/issueSource";
import type {
  CardIssueDto,
  IssueCommentDto,
  IssueDto,
  IssuePageDto,
  IssueSourceDto,
  IssueSummaryDto,
  SaveIssueSourceBody,
} from "@/infrastructure/generated/bindings";

function mapSummary(dto: IssueSummaryDto): IssueSummary {
  return {
    number: dto.number,
    title: dto.title,
    kind: dto.kind,
    state: dto.state,
    assignee: dto.assignee ?? null,
    card: dto.card ? { id: dto.card.id, stage: dto.card.stage as CardStage } : null,
  };
}

function mapComment(dto: IssueCommentDto): IssueComment {
  return {
    id: dto.id,
    author: dto.author,
    text: dto.text,
    writtenAtUnixMs: dto.written_at_unix_ms ?? 0,
  };
}

export function mapIssuePage(dto: IssuePageDto): IssuePage {
  return { issues: dto.issues.map(mapSummary), total: dto.total, pageSize: dto.page_size };
}

export function mapIssue(dto: IssueDto): Issue {
  return {
    ...mapSummary(dto.summary),
    page: dto.page,
    description: dto.description,
    priority: dto.priority ?? null,
    version: dto.version ?? null,
    dueDate: dto.due_date ?? null,
    author: dto.author,
    openedAtUnixMs: dto.opened_at_unix_ms ?? 0,
    attachments: dto.attachments.map((own) => ({ name: own.name, bytes: own.bytes ?? 0 })),
    comments: dto.comments.map(mapComment),
  };
}

export function mapIssueSource(dto: IssueSourceDto): IssueSource {
  return {
    address: dto.address,
    encrypted: dto.encrypted,
    project: dto.project ?? null,
    cardTypes: Object.fromEntries(
      dto.card_types.map((own) => [own.kind, own.card_type as CardType]),
    ),
    key: dto.key as IssueSource["key"],
    previousAddress: dto.previous_address ?? null,
  };
}

export function toSaveIssueSourceBody(choice: IssueSourceChoice): SaveIssueSourceBody {
  return {
    address: choice.address,
    project: choice.project,
    card_types: Object.entries(choice.cardTypes).map(([kind, card_type]) => ({ kind, card_type })),
  };
}

export function mapCardIssue(dto: CardIssueDto): CardIssue {
  return {
    number: dto.number,
    page: dto.page,
    title: dto.title ?? null,
    description: dto.description ?? null,
    state: dto.state ?? null,
    unread: dto.unread ? { code: dto.unread, subject: dto.unread_subject ?? "" } : null,
    change: dto.change
      ? {
          titleBefore: dto.change.title_before ?? null,
          descriptionBefore: dto.change.description_before ?? null,
          newComments: dto.change.new_comments.map(mapComment),
        }
      : null,
    cardWasEdited: dto.card_was_edited,
  };
}
