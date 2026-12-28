import { TrustActionDialog } from "@/presentation/features/actions/TrustActionDialog";
import { SharedFolderChoice } from "@/presentation/features/sessions/SharedFolderChoice";
import { SharedFolderNotice } from "@/presentation/features/sessions/SharedFolderNotice";
import type { ConversationPlaceState } from "@/presentation/features/sessions/useConversationStart";

/** Where a new conversation works, when that is a question, and the commands to read before. */
export function ConversationPlace({ place }: { place: ConversationPlaceState }) {
  const { projectId, other, copies, unread, reading, setReading, begin } = place;
  return (
    <>
      {other && copies === "ask" ? (
        <SharedFolderChoice
          agent={other}
          separateCopy={place.wantsCopy}
          onChange={place.setWantsCopy}
        />
      ) : null}
      {other && copies === "never" ? <SharedFolderNotice agent={other} /> : null}
      <TrustActionDialog
        projectId={projectId}
        action={reading ? (unread[0] ?? null) : null}
        onTrusted={() => {
          // The others come one after the other, as the list is read again.
          if (unread.length <= 1) {
            setReading(false);
            begin();
          }
        }}
        onCancel={() => setReading(false)}
      />
    </>
  );
}
