import { useErrorText } from "@/presentation/hooks/useErrorText";

/** Says why a request failed, in the language of the person. `fallback` is a catalog key. */
export function RequestErrorText({ error, fallback }: { error: unknown; fallback?: string }) {
  return <>{useErrorText()(error, fallback)}</>;
}
