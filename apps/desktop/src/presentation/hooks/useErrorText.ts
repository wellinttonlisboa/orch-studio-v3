import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { describeRequestError } from "@/application/errors/describeRequestError";

/** Says why a request failed, in the language of the person. `fallback` is a catalog key. */
export function useErrorText(): (error: unknown, fallback?: string) => string {
  const { t } = useTranslation();
  return useCallback(
    (error, fallback) => {
      const { keys, values } = describeRequestError(error, fallback);
      return t(keys, values);
    },
    [t],
  );
}
