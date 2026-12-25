import { shell } from "electron";

/** Rejects non-HTTP(S) protocols before opening a URL in the system browser. */
export function parseHttpOrHttpsUrl(url: string): URL {
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    throw new TypeError("Invalid URL");
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    throw new TypeError(`Blocked external URL protocol: ${parsed.protocol}`);
  }
  return parsed;
}

export async function openHttpOrHttpsExternal(url: string): Promise<void> {
  parseHttpOrHttpsUrl(url);
  await shell.openExternal(url);
}