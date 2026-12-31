/** A stacked slide-over surface. The list stays visible beside the selected item. */
export type ShellPanelKind =
  "page" | "cardList" | "card" | "journey" | "file" | "diff" | "terminal";

export type ShellPanel = {
  id: string;
  kind: ShellPanelKind;
  href: string;
  cardId: string | null;
  path: string | null;
  initiativeId: string | null;
};

export type ShellPanelLocation = {
  pathname: string;
  search: Record<string, unknown>;
};

const PAGE_KINDS: Record<string, ShellPanelKind> = {
  "/": "page",
  "/workspaces": "cardList",
  "/mission-control": "page",
  "/needs-you": "page",
  "/registry": "page",
  "/initiatives": "page",
  "/knowledge": "page",
  "/board": "page",
  "/git": "diff",
  "/sessions": "terminal",
  "/file": "file",
  "/settings": "page",
};

function searchValue(search: Record<string, unknown>, key: string): string | null {
  const value = search[key];
  return typeof value === "string" && value.length > 0 ? value : null;
}

/** Builds a href from a path and its search values. */
export function shellHrefOf(pathname: string, search: Record<string, unknown>): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(search)) {
    if (typeof value === "string" && value.length > 0) {
      params.set(key, value);
    }
  }
  const query = params.toString();
  return query ? `${pathname}?${query}` : pathname;
}

function panel(
  kind: ShellPanelKind,
  href: string,
  extras: Partial<Pick<ShellPanel, "cardId" | "path" | "initiativeId">> = {},
): ShellPanel {
  return {
    id: `${kind}:${href}`,
    kind,
    href,
    cardId: extras.cardId ?? null,
    path: extras.path ?? null,
    initiativeId: extras.initiativeId ?? null,
  };
}

/** Maps the current route onto the stacked panels that should be open. */
export function shellPanelsFromLocation(location: ShellPanelLocation): ShellPanel[] {
  const pathname = location.pathname.replace(/\/$/, "") || "/";
  const search = location.search;
  const href = shellHrefOf(pathname === "" ? "/" : pathname, search);

  if (pathname.startsWith("/board/") && pathname !== "/board") {
    const cardId = decodeURIComponent(pathname.slice("/board/".length).split("/")[0] ?? "");
    const chat = searchValue(search, "view") === "chat";
    const list = panel("cardList", "/workspaces");
    const card = panel(chat ? "card" : "journey", href, { cardId: cardId || null });
    return [list, card];
  }

  if (pathname === "/file") {
    const cardId = searchValue(search, "card");
    const path = searchValue(search, "path");
    const panels: ShellPanel[] = [panel("cardList", "/workspaces")];
    if (cardId) {
      panels.push(panel("card", `/board/${cardId}?view=chat`, { cardId }));
    }
    panels.push(panel("file", href, { cardId, path }));
    return panels;
  }

  if (pathname === "/git") {
    const cardId = searchValue(search, "card");
    const path = searchValue(search, "file");
    const panels: ShellPanel[] = [panel("cardList", "/workspaces")];
    if (cardId) {
      panels.push(panel("card", `/board/${cardId}?view=chat`, { cardId }));
    }
    panels.push(panel("diff", href, { cardId, path }));
    return panels;
  }

  if (pathname.startsWith("/initiatives/") && pathname !== "/initiatives") {
    const initiativeId = decodeURIComponent(
      pathname.slice("/initiatives/".length).split("/")[0] ?? "",
    );
    return [panel("page", href, { initiativeId: initiativeId || null })];
  }

  const kind = PAGE_KINDS[pathname] ?? "page";
  return [
    panel(kind, href, {
      cardId: searchValue(search, "card"),
      path: searchValue(search, "path") ?? searchValue(search, "file"),
    }),
  ];
}

/** Href to open after Esc closes the top stacked panel. */
export function hrefAfterClosingTopPanel(panels: ShellPanel[]): string {
  if (panels.length <= 1) {
    return panels[0]?.href === "/workspaces" ? "/" : (panels[0]?.href ?? "/");
  }
  return panels[panels.length - 2]?.href ?? "/";
}

/** Count of stacked panels that sit above a page. */
export function openStackedPanelCount(panels: ShellPanel[]): number {
  return panels.filter((own) => own.kind !== "page").length;
}
