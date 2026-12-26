import type { HttpErrorBody } from "@/application/errors/httpRequestError";

export { HttpRequestError } from "@/application/errors/httpRequestError";
export type { HttpErrorBody };

export async function readHttpErrorBody(response: Response): Promise<HttpErrorBody | null> {
  const contentType = response.headers.get("content-type") ?? "";
  if (!contentType.includes("application/json")) {
    return null;
  }
  try {
    return (await response.json()) as HttpErrorBody;
  } catch {
    return null;
  }
}
