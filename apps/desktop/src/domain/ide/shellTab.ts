/** A page that can sit in the editor tab strip. */
export type ShellTabKind =
  | "overview"
  | "missionControl"
  | "needsYou"
  | "registry"
  | "initiatives"
  | "initiative"
  | "knowledge"
  | "board"
  | "agent"
  | "journey"
  | "diff"
  | "terminal"
  | "file"
  | "settings"
  | "page";

export type ShellTab = {
  id: string;
  kind: ShellTabKind;
  href: string;
  cardId: string | null;
  path: string | null;
  initiativeId: string | null;
};

export type ShellTabLocation = {
  pathname: string;
  search: Record<string, unknown>;
};

const PAGE_KINDS: Record<string, ShellTabKind> = {
  "/": "overview",
  "/mission-control": "missionControl",
  "/needs-you": "needsYou",
  "/registry": "registry",
  "/initiatives": "initiatives",
  "/knowledge": "knowledge",
  "/board": "board",
  "/git": "diff",
  "/sessions": "terminal",
  "/file": "file",
  "/settings": "settings",
};

function searchValue(search: Record<string, unknown>, key: string): string | null {
  const value = search[key];
  return typeof value === "string" && value.length > 0 ? value : null;
}

function hrefOf(pathname: string, search: Record<string, unknown>): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(search)) {
    if (typeof value === "string" && value.length > 0) {
      params.set(key, value);
    }
  }
  const query = params.toString();
  return query ? `${pathname}?${query}` : pathname;
}

/** Stable id of a shell tab from its route. */
export function shellTabId(kind: ShellTabKind, href: string): string {
  return `${kind}:${href}`;
}

/** Maps the current route to the editor tab that should be active. */
export function shellTabFromLocation(location: ShellTabLocation): ShellTab {
  const pathname = location.pathname.replace(/\/$/, "") || "/";
  const search = location.search;
  const href = hrefOf(pathname === "" ? "/" : pathname, search);

  if (pathname.startsWith("/board/") && pathname !== "/board") {
    const cardId = decodeURIComponent(pathname.slice("/board/".length).split("/")[0] ?? "");
    const chat = searchValue(search, "view") === "chat";
    const kind: ShellTabKind = chat ? "agent" : "journey";
    return {
      id: shellTabId(kind, href),
      kind,
      href,
      cardId: cardId || null,
      path: null,
      initiativeId: null,
    };
  }

  if (pathname.startsWith("/initiatives/") && pathname !== "/initiatives") {
    const initiativeId = decodeURIComponent(
      pathname.slice("/initiatives/".length).split("/")[0] ?? "",
    );
    return {
      id: shellTabId("initiative", href),
      kind: "initiative",
      href,
      cardId: null,
      path: null,
      initiativeId: initiativeId || null,
    };
  }

  const kind = PAGE_KINDS[pathname] ?? "page";
  return {
    id: shellTabId(kind, href),
    kind,
    href,
    cardId: searchValue(search, "card"),
    path: searchValue(search, "path") ?? searchValue(search, "file"),
    initiativeId: null,
  };
}

/** Whether two tabs name the same editor surface. */
export function sameShellTab(left: ShellTab, right: ShellTab): boolean {
  return left.id === right.id;
}
