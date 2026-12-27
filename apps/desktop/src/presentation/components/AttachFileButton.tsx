import { Paperclip } from "lucide-react";
import type { RefObject } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { useSelectedLines } from "@/presentation/hooks/useSelectedLines";
import { useMessageInboxStore } from "@/stores/messageInboxStore";

type AttachFileButtonProps = {
  path: string;
  /** Where its text is: only the lines that are selected there go. */
  text: RefObject<HTMLElement | null>;
};

/** Brings a file, or some of its lines, to the message that is being written. */
export function AttachFileButton({ path, text }: AttachFileButtonProps) {
  const { t } = useTranslation();
  const { open, put } = useMessageInboxStore();
  const lines = useSelectedLines(text);
  if (!open) {
    return null;
  }
  const [first, last] = lines ?? [0, 0];
  const what =
    lines === null ? "files.attach" : first === last ? "files.attachLine" : "files.attachLines";
  return (
    <Button
      type="button"
      size="xs"
      variant="outline"
      // The selection stays.
      onMouseDown={(event) => event.preventDefault()}
      onClick={() => put({ type: "file", path, lines })}
    >
      <Paperclip aria-hidden />
      {t(what, { first, last })}
    </Button>
  );
}
