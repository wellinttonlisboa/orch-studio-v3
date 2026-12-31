type NavigateLike = (options: { to: string; search?: Record<string, string> }) => unknown;

/** Opens a stored shell href, including its search string. */
export function navigateShellHref(navigate: NavigateLike, href: string): void {
  const [path, query] = href.split("?");
  const search = Object.fromEntries(new URLSearchParams(query ?? ""));
  void navigate({ to: path || "/", search });
}
