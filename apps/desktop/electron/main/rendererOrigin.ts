import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const moduleDir = path.dirname(fileURLToPath(import.meta.url));

/** The one page this app shows: the Vite dev server or the packaged index file. */
export function resolveRendererUrl(): string {
  return (
    process.env.MAIN_WINDOW_VITE_DEV_SERVER_URL ??
    pathToFileURL(path.join(moduleDir, "../../dist/index.html")).toString()
  );
}

/** Origin of the page as browsers write it; pages loaded from a file are `null`. */
export function rendererOrigin(rendererUrl: string): string {
  const url = new URL(rendererUrl);
  return url.protocol === "file:" ? "null" : url.origin;
}

/** Whether `target` is a page of this app rather than another site or file. */
export function isRendererPage(rendererUrl: string, target: string): boolean {
  if (!URL.canParse(target)) {
    return false;
  }
  const page = new URL(rendererUrl);
  const candidate = new URL(target);
  return page.protocol === "file:"
    ? candidate.protocol === "file:" && candidate.pathname === page.pathname
    : candidate.origin === page.origin;
}
