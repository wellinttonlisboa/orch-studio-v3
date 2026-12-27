import { CardIssuePane } from "@/presentation/features/card-journey/CardIssuePane";
import { CardMergeRequestPane } from "@/presentation/features/card-journey/CardMergeRequestPane";

type CardLinksProps = { projectId: string; cardId: string };

/** What the card has in other services. */
export function CardLinks({ projectId, cardId }: CardLinksProps) {
  return (
    <>
      <CardMergeRequestPane projectId={projectId} cardId={cardId} />
      <CardIssuePane projectId={projectId} cardId={cardId} />
    </>
  );
}
