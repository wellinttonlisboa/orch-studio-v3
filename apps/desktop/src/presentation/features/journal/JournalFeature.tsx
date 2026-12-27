import { useState } from "react";
import type { JournalEntry } from "@/domain/journal/journalEntry";
import type { TerminalPlace } from "@/domain/terminal/terminal";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { JournalInspectorDrawer } from "@/presentation/features/journal/JournalInspectorDrawer";
import { JournalView } from "@/presentation/features/journal/JournalView";
import { useUiStore } from "@/stores/uiStore";

function placeOf({ projectId, cardId }: JournalEntry): TerminalPlace {
  if (!projectId) {
    return { type: "home" };
  }
  return cardId ? { type: "card", projectId, cardId } : { type: "project", projectId };
}

/** What ran on this computer, by agents, checks, and automations. */
export function JournalFeature() {
  const projectId = useUiStore((s) => s.activeProjectId);
  const { open } = useBottomTerminals();
  const [entryId, setEntryId] = useState<string | null>(null);
  return (
    <div className="flex h-full min-h-0" data-testid="journal" data-workbench>
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <JournalView
          // Another project begins with its own entries.
          key={projectId}
          defaultProjectId={projectId}
          selectedEntryId={entryId}
          onSelectEntry={setEntryId}
        />
      </div>
      <JournalInspectorDrawer
        entryId={entryId}
        onClose={() => setEntryId(null)}
        onRerun={(entry) => {
          if (entry.commandOrTitle.kind === "written") {
            open(placeOf(entry), entry.commandOrTitle.text);
          }
        }}
      />
    </div>
  );
}
