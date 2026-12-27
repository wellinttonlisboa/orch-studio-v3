import { type ReactNode, useEffect, useMemo } from "react";
import { createPortal } from "react-dom";
import {
  type PageTab,
  useBottomPanel,
} from "@/presentation/features/bottom-panel/bottomPanelContext";
import { useWorkbenchStore } from "@/stores/workbenchStore";

type PageTabsProps = {
  tabs: PageTab[];
  /** Shown while the person did not pick one. */
  first: string;
  /** The view of a tab. */
  children: (id: string) => ReactNode;
};

/** Views of a page that belong in the panel at the bottom, beside the terminals. */
export function PageTabs({ tabs, first, children }: PageTabsProps) {
  const { setPage, body } = useBottomPanel();
  const picked = useWorkbenchStore((s) => s.bottomTab);
  // The page draws often; its tabs change only now and then.
  const written = JSON.stringify({ tabs, first });
  const own = useMemo(() => JSON.parse(written) as { tabs: PageTab[]; first: string }, [written]);
  useEffect(() => setPage(own), [own, setPage]);
  useEffect(() => () => setPage(null), [setPage]);

  // The body is there only while the panel shows a view of the page.
  const known = picked?.type === "page" && tabs.some((tab) => tab.id === picked.id);
  const active = known ? picked.id : first;
  return body ? createPortal(children(active), body) : null;
}
