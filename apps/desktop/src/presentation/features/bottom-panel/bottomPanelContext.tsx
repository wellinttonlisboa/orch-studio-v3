import { createContext, type ReactNode, useContext, useMemo, useState } from "react";

/** A view of the open page in the panel at the bottom. */
export type PageTab = {
  id: string;
  label: string;
  count?: string;
  working?: boolean;
};

type PageTabs = {
  tabs: PageTab[];
  /** Shown while the person did not pick one. */
  first: string;
};

type BottomPanelValue = {
  page: PageTabs | null;
  setPage: (page: PageTabs | null) => void;
  /** Where the page draws the view of its tab. */
  body: HTMLElement | null;
  setBody: (body: HTMLElement | null) => void;
};

const BottomPanelContext = createContext<BottomPanelValue | null>(null);

/** Lets the page that is open put its views in the panel at the bottom. */
export function BottomPanelProvider({ children }: { children: ReactNode }) {
  const [page, setPage] = useState<PageTabs | null>(null);
  const [body, setBody] = useState<HTMLElement | null>(null);
  const value = useMemo(() => ({ page, setPage, body, setBody }), [page, body]);
  return <BottomPanelContext.Provider value={value}>{children}</BottomPanelContext.Provider>;
}

export function useBottomPanel(): BottomPanelValue {
  const value = useContext(BottomPanelContext);
  if (!value) {
    throw new Error("BottomPanelProvider is missing");
  }
  return value;
}
