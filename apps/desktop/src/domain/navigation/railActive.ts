/** Paths that own a rail item. */
const RAIL_ROUTES = [
  "/",
  "/workspaces",
  "/mission-control",
  "/needs-you",
  "/board",
  "/knowledge",
  "/settings",
] as const;

export type RailRoute = (typeof RAIL_ROUTES)[number];

function normalizePath(pathname: string): string {
  return pathname.replace(/\/$/, "") || "/";
}

/** Card, file, git, and session surfaces that sit above a rail page. */
export function isStackedShellPath(pathname: string): boolean {
  const path = normalizePath(pathname);
  return (
    (path.startsWith("/board/") && path !== "/board") ||
    path === "/file" ||
    path === "/git" ||
    path === "/sessions"
  );
}

/** Rail route that owns this path, or null when the path is stacked or overflow. */
export function railRouteOf(pathname: string): RailRoute | null {
  const path = normalizePath(pathname);
  if (path === "/") {
    return "/";
  }
  for (const route of RAIL_ROUTES) {
    if (route === "/") {
      continue;
    }
    if (path === route || path.startsWith(`${route}/`)) {
      if (route === "/board" && path.startsWith("/board/")) {
        return null;
      }
      return route;
    }
  }
  return null;
}

/** Exactly one rail item is current: the stacked origin, or the owning route. */
export function railItemIsActive(to: string, pathname: string, stackedOrigin: string): boolean {
  if (isStackedShellPath(pathname)) {
    return to === stackedOrigin;
  }
  return railRouteOf(pathname) === to;
}
