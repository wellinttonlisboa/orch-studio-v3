const defaultBaseUrl = "http://127.0.0.1:9470";

export function resolveApiBaseUrl(): string {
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
