import { useTranslation } from "react-i18next";
import { describeRequestError } from "@/application/errors/describeRequestError";

/** Says why a request failed, in the language of the person. */
export function RequestErrorText({ error }: { error: unknown }) {
  const { t } = useTranslation();
  const { keys, values } = describeRequestError(error);
  return <>{t(keys, values)}</>;
}
