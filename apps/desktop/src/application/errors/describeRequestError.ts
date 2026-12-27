import { HttpRequestError } from "@/application/errors/httpRequestError";

/** Translatable description of a failure: catalog keys, most specific first. */
export type ErrorDescription = {
  keys: string[];
  values: Record<string, string | number>;
};

/** `fallback` is the key for a refusal without a message of its own. */
export function describeRequestError(error: unknown, fallback = "errors.http"): ErrorDescription {
  if (error instanceof TypeError) {
    // What `fetch` throws when nobody answers.
    return { keys: ["errors.unreachable"], values: {} };
  }
  if (!(error instanceof HttpRequestError)) {
    return { keys: ["errors.unexpected"], values: {} };
  }
  const code = error.body?.code;
  return {
    keys: [...(code ? [`errors.${code}`] : []), fallback],
    values: { status: error.status, subject: error.body?.subject ?? "" },
  };
}
