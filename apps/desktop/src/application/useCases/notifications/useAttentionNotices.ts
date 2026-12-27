import { useEffect, useRef } from "react";
import { useGateways } from "@/application/gateways";
import type { PersonNotice } from "@/application/ports/personNotices";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";
import { useAttentionSettings } from "@/application/useCases/settings/useAttentionSettings";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { deservesNotice } from "@/domain/notifications/attentionNotice";

type AttentionNotices = {
  say(item: AttentionItem): Omit<PersonNotice, "id">;
  open(item: AttentionItem): void;
};

/** Tells a person who is looking at something else what began to need them. */
export function useAttentionNotices({ say, open }: AttentionNotices): void {
  const { personNotices } = useGateways();
  const items = useAttentionFeed().data;
  const settings = useAttentionSettings().data;
  const known = useRef<Set<string> | null>(null);
  const latest = useRef({ items, say, open });
  latest.current = { items, say, open };

  useEffect(() => {
    if (!items || !settings) {
      return;
    }
    const before = known.current;
    known.current = new Set(items.map((item) => item.id));
    // What already waited when the app opened is on the screen.
    if (before === null || personNotices.isWatching()) {
      return;
    }
    for (const item of items) {
      if (!before.has(item.id) && deservesNotice(item, settings)) {
        void personNotices.tell({ id: item.id, ...latest.current.say(item) });
      }
    }
  }, [items, personNotices, settings]);

  useEffect(
    () =>
      personNotices.onOpened((id) => {
        const item = latest.current.items?.find((own) => own.id === id);
        if (item) {
          latest.current.open(item);
        }
      }),
    [personNotices],
  );
}
