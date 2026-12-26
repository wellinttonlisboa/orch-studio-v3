import { HttpRequestError } from "@/application/errors/httpRequestError";
import { readOrchDesktopApi } from "@/infrastructure/desktop/orchDesktopApi";
import { readHttpErrorBody } from "@/infrastructure/transport/http/httpError";

const defaultBaseUrl = "http://127.0.0.1:9470";

export function resolveApiBaseUrl(): string {
  const injected = readOrchDesktopApi()?.apiBaseUrl;
  if (injected) {
    return injected;
  }
  return import.meta.env.VITE_ORCH_API_URL ?? defaultBaseUrl;
}

export function apiUrl(path: string, baseUrl: string): string {
  return `${baseUrl.replace(/\/$/, "")}${path}`;
}

export async function getJson<T>(url: string): Promise<T> {
  const response = await fetch(url, {
    headers: { Accept: "application/json" },
  });
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} for ${url}`);
  }
  return (await response.json()) as T;
}

export async function postJson<T>(url: string, body: unknown): Promise<T> {
  const response = await fetch(url, {
    method: "POST",
    headers: { Accept: "application/json", "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!response.ok) {
    const errorBody = await readHttpErrorBody(response);
    throw new HttpRequestError(`HTTP ${response.status} for ${url}`, response.status, errorBody);
  }
  const text = await response.text();
  if (!text) {
    return undefined as T;
  }
  return JSON.parse(text) as T;
}

export async function patchJson<T>(url: string, body: unknown): Promise<T> {
  const response = await fetch(url, {
    method: "PATCH",
    headers: { Accept: "application/json", "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} for ${url}`);
  }
  const text = await response.text();
  if (!text) {
    return undefined as T;
  }
  return JSON.parse(text) as T;
}

export async function putJson<T = void>(url: string, body: unknown): Promise<T> {
  const response = await fetch(url, {
    method: "PUT",
    headers: { Accept: "application/json", "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} for ${url}`);
  }
  const text = await response.text();
  if (!text) {
    return undefined as T;
  }
  return JSON.parse(text) as T;
}

export async function deleteJson(url: string): Promise<void> {
  const response = await fetch(url, {
    method: "DELETE",
    headers: { Accept: "application/json" },
  });
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} for ${url}`);
  }
}

export async function deleteJsonBody<T>(url: string): Promise<T> {
  const response = await fetch(url, {
    method: "DELETE",
    headers: { Accept: "application/json" },
  });
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} for ${url}`);
  }
  const text = await response.text();
  if (!text) {
    throw new Error(`Empty DELETE response from ${url}`);
  }
  return JSON.parse(text) as T;
}

export async function postRaw(url: string, body: string): Promise<void> {
  const response = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "text/plain; charset=utf-8" },
    body,
  });
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} for ${url}`);
  }
}
