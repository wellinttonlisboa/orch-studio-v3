import { HttpRequestError } from "@/application/errors/httpRequestError";

/** Translatable description of a failure: catalog keys, most specific first. */
export type ErrorDescription = {
  keys: string[];
  values: Record<string, string | number>;
};

export function describeRequestError(error: unknown): ErrorDescription {
  if (!(error instanceof HttpRequestError)) {
    return { keys: ["errors.unreachable"], values: {} };
  }
  const code = error.body?.code;
  return {
    keys: [...(code ? [`errors.${code}`] : []), "errors.http"],
    values: { status: error.status, subject: error.body?.subject ?? "" },
  };
}
