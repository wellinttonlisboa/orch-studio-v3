import { readDesktopApi } from "@/infrastructure/desktop/desktopApi";
import { readAsDataUrl } from "@/infrastructure/files/readAsDataUrl";
import { HttpRequestError, readHttpErrorBody } from "@/infrastructure/transport/http/httpError";

/** The desktop shell injects the sidecar address; in a browser the dev server proxies `/api`. */
export function resolveApiBaseUrl(): string {
  return readDesktopApi()?.apiBaseUrl ?? "";
}

export function apiUrl(path: string, baseUrl: string): string {
  return `${baseUrl.replace(/\/$/, "")}${path}`;
}

const JSON_CONTENT = "application/json";

async function send(url: string, init: RequestInit): Promise<Response> {
  const response = await fetch(url, init);
  if (!response.ok) {
    const body = await readHttpErrorBody(response);
    throw new HttpRequestError(`HTTP ${response.status} for ${url}`, response.status, body);
  }
  return response;
}

async function sendJson<T>(method: string, url: string, body: unknown): Promise<T> {
  const response = await send(url, {
    method,
    headers: { Accept: JSON_CONTENT, "Content-Type": JSON_CONTENT },
    body: JSON.stringify(body),
  });
  const text = await response.text();
  return (text ? JSON.parse(text) : undefined) as T;
}

export async function getJson<T>(url: string): Promise<T> {
  const response = await send(url, { headers: { Accept: JSON_CONTENT } });
  return (await response.json()) as T;
}

/** Reads a file as a `data:` address, which the page can show. */
export async function getFile(url: string): Promise<string> {
  return readAsDataUrl(await (await send(url, {})).blob());
}

export function postJson<T>(url: string, body: unknown): Promise<T> {
  return sendJson("POST", url, body);
}

export function patchJson<T>(url: string, body: unknown): Promise<T> {
  return sendJson("PATCH", url, body);
}

export function putJson<T = void>(url: string, body: unknown): Promise<T> {
  return sendJson("PUT", url, body);
}

export async function deleteJson(url: string): Promise<void> {
  await send(url, { method: "DELETE", headers: { Accept: JSON_CONTENT } });
}

export async function deleteJsonBody<T>(url: string): Promise<T> {
  const response = await send(url, { method: "DELETE", headers: { Accept: JSON_CONTENT } });
  return (await response.json()) as T;
}

export async function postRaw(url: string, body: string): Promise<void> {
  await send(url, {
    method: "POST",
    headers: { "Content-Type": "text/plain; charset=utf-8" },
    body,
  });
}
