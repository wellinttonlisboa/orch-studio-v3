import { useNeedsYouSnapshot } from "@/application/useCases/needsYou/useNeedsYouSnapshot";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { NeedsYouExpandedCard } from "@/presentation/features/needs-you/NeedsYouExpandedCard";
import { NeedsYouRailButton } from "@/presentation/features/needs-you/NeedsYouRailButton";

/** Inbox for everything that waits on the person, in the rail or the expanded sidebar. */
export function NeedsYouNavSection({ collapsed }: { collapsed: boolean }) {
  const { activeProjectId } = useActiveProject();
  const snapshot = useNeedsYouSnapshot(activeProjectId);

  if (!activeProjectId) {
    return null;
  }

  if (collapsed) {
    return (
      <NeedsYouRailButton
        items={snapshot.items}
        destination={snapshot.destination}
        total={snapshot.total}
        loading={snapshot.loading}
      />
    );
  }

  return (
    <NeedsYouExpandedCard
      items={snapshot.items}
      total={snapshot.total}
      loading={snapshot.loading}
    />
  );
}
