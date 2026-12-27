import { useCallback, useMemo, useRef, useState } from "react";
import { useGateways } from "@/application/gateways";
import { useNamesWithSecrets } from "@/application/useCases/projectFiles/useNamesWithSecrets";
import {
  attachmentKey,
  fileNameOf,
  type Mentioned,
  type NewAttachment,
  type NewMessage,
} from "@/domain/agentSession/attachment";
import { piecesOf } from "@/domain/agentSession/mention";

export type DraftItem = {
  key: string;
  attachment: NewAttachment;
  /** Words of the text that stand for it. Without them in the text it does not go. */
  token: string | null;
  /** Its name says that it may have a credential, and the person did not decide yet. */
  doubtful: boolean;
};

export type MessageDraft = {
  text: string;
  setText: (text: string) => void;
  /** What goes with the message without being in the text. */
  attached: DraftItem[];
  /** What waits for a decision of the person. */
  doubts: DraftItem[];
  /** Names of files that cannot go. */
  refused: string[];
  /** The words of the text that stand for something. */
  tokens: string[];
  hasImages: boolean;
  /** Whether everything that goes with it was read and decided. */
  ready: boolean;
  add: (attachments: NewAttachment[]) => void;
  addFiles: (files: File[]) => void;
  mention: (attachment: Mentioned, token: string) => void;
  accept: (key: string) => void;
  remove: (key: string) => void;
  forgive: (name: string) => void;
  message: () => NewMessage;
  clear: () => void;
};

/** A message while it is written, with what goes along. */
export function useMessageDraft(): MessageDraft {
  const { attachedFiles } = useGateways();
  const namesWithSecrets = useNamesWithSecrets();
  const [text, setText] = useState("");
  const [items, setItems] = useState<DraftItem[]>([]);
  const [refused, setRefused] = useState<string[]>([]);
  const [reading, setReading] = useState(0);
  /** What was still being read when the draft was cleared does not come back. */
  const round = useRef(0);

  const keep = useCallback(
    async (attachments: NewAttachment[], token: string | null) => {
      const own = round.current;
      setReading((now) => now + 1);
      const names = attachments.map(fileNameOf).filter((name) => name !== null);
      const doubtful = new Set(await namesWithSecrets(names));
      setReading((now) => now - 1);
      if (own !== round.current) {
        return;
      }
      setItems((now) => {
        const kept = new Map(now.map((item) => [item.key, item]));
        // The same words stand for one thing: the last that was picked.
        for (const item of token === null ? [] : now) {
          if (item.token === token) {
            kept.delete(item.key);
          }
        }
        for (const attachment of attachments) {
          const key = attachmentKey(attachment);
          const name = fileNameOf(attachment);
          const before = kept.get(key);
          kept.set(key, {
            key,
            attachment,
            // One that was attached stays so even if the text also has it.
            token: before && before.token === null ? null : token,
            doubtful: before ? before.doubtful : name !== null && doubtful.has(name),
          });
        }
        return [...kept.values()];
      });
    },
    [namesWithSecrets],
  );

  const add = useCallback((attachments: NewAttachment[]) => void keep(attachments, null), [keep]);
  const addFiles = useCallback(
    async (files: File[]) => {
      const own = round.current;
      setReading((now) => now + 1);
      const read = await Promise.all(files.map((file) => attachedFiles.read(file)));
      setReading((now) => now - 1);
      if (own !== round.current) {
        return;
      }
      const lost = files.filter((_, place) => read[place] === null).map((file) => file.name);
      setRefused((now) => [...new Set([...now, ...lost])]);
      await keep(
        read.filter((attachment) => attachment !== null),
        null,
      );
    },
    [attachedFiles, keep],
  );

  const all = useMemo(() => items.flatMap(({ token }) => token ?? []), [items]);
  const tokens = useMemo(
    () => piecesOf(text, all).flatMap((piece) => (piece.mention ? piece.text : [])),
    [all, text],
  );
  const going = items.filter((item) => item.token === null || tokens.includes(item.token));
  const decided = going.filter((item) => !item.doubtful);
  const doubts = going.filter((item) => item.doubtful);

  return {
    text,
    setText,
    attached: decided.filter((item) => item.token === null),
    doubts,
    refused,
    tokens,
    hasImages: decided.some((item) => item.attachment.type === "image"),
    ready: reading === 0 && doubts.length === 0,
    add,
    addFiles: (files) => void addFiles(files),
    mention: (attachment, token) => void keep([attachment], token),
    accept: (key) =>
      setItems((now) => now.map((own) => (own.key === key ? { ...own, doubtful: false } : own))),
    remove: (key) => setItems((now) => now.filter((own) => own.key !== key)),
    forgive: (name) => setRefused((now) => now.filter((own) => own !== name)),
    message: () => ({
      content: text.trim(),
      attachments: decided.map((item) => item.attachment),
    }),
    clear: () => {
      round.current += 1;
      setText("");
      setItems([]);
      setRefused([]);
    },
  };
}
