import { createFileRoute } from "@tanstack/react-router";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { MergeRequestReview } from "@/presentation/features/merge-requests/MergeRequestReview";

export const Route = createFileRoute("/merge-requests/$number")({
  params: {
    parse: ({ number }) => ({ number: Number(number) }),
    stringify: ({ number }) => ({ number: String(number) }),
  },
  component: MergeRequestPage,
});

function MergeRequestPage() {
  const { number } = Route.useParams();
  const { activeProjectId } = useActiveProject();
  return activeProjectId === null ? null : (
    <MergeRequestReview
      key={`${activeProjectId}-${number}`}
      projectId={activeProjectId}
      number={number}
    />
  );
}
