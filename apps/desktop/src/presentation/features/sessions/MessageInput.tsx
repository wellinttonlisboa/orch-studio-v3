import {
  type ClipboardEvent,
  type KeyboardEvent,
  type RefObject,
  useId,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { mentionAt, piecesOf } from "@/domain/agentSession/mention";
import { MentionMenu, mentionOptionId } from "@/presentation/features/sessions/MentionMenu";
import {
  type MentionOption,
  useMentionOptions,
} from "@/presentation/features/sessions/useMentionOptions";
import type { MessageDraft } from "@/presentation/features/sessions/useMessageDraft";
import { cn } from "@/presentation/lib/cn";

type MessageInputProps = {
  projectId: string;
  /** The conversation, when it already began: `@` looks where it works. */
  sessionId?: string;
  draft: MessageDraft;
  placeholder: string;
  onSend: () => void;
  inputRef: RefObject<HTMLTextAreaElement | null>;
};

const LETTERS = "px-1 pt-0.5 text-sm leading-[21px]";

/** The text of a message. `@` and `/` open what can be mentioned. */
export function MessageInput({
  projectId,
  sessionId,
  draft,
  placeholder,
  onSend,
  inputRef,
}: MessageInputProps) {
  const { t } = useTranslation();
  const menuId = useId();
  const marks = useRef<HTMLDivElement>(null);
  const [caret, setCaret] = useState(0);
  const [place, setPlace] = useState(0);
  /** Where a mention begins that the person does not want to complete. */
  const [closedAt, setClosedAt] = useState<number | null>(null);
  const { text } = draft;

  const query = useMemo(() => mentionAt(text, caret), [text, caret]);
  const groups = useMentionOptions(projectId, query?.start === closedAt ? null : query, sessionId);
  const options = groups.flatMap((group) => group.options);
  const active = options[Math.min(place, options.length - 1)];
  const pieces = useMemo(() => piecesOf(text, draft.tokens), [text, draft.tokens]);

  const moved = (input: HTMLTextAreaElement) => {
    // With a piece selected nothing is being completed.
    const at = input.selectionStart === input.selectionEnd ? input.selectionStart : 0;
    setCaret(at);
    if (mentionAt(input.value, at)?.start !== query?.start) {
      setPlace(0);
      setClosedAt(null);
    }
  };
  const pick = (option: MentionOption) => {
    if (!query) {
      return;
    }
    // Two files with the same name are told by their paths.
    const { attachment } = option;
    const taken = draft.tokens.includes(option.token) && "path" in attachment;
    const token = taken ? `@${attachment.path}` : option.token;
    const after = text.slice(caret).replace(/^\S*/, "");
    const before = `${text.slice(0, query.start)}${token}${/^\s/.test(after) ? "" : " "}`;
    draft.setText(before + after);
    draft.mention(attachment, token);
    setPlace(0);
    const end = before.length + (/^\s/.test(after) ? 1 : 0);
    setCaret(end);
    requestAnimationFrame(() => inputRef.current?.setSelectionRange(end, end));
  };
  const press = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    // Enter may also end the writing of an accent or of a character.
    if (event.nativeEvent.isComposing) {
      return;
    }
    if (active) {
      const step = { ArrowUp: -1, ArrowDown: 1 }[event.key];
      if (step) {
        event.preventDefault();
        setPlace((options.indexOf(active) + step + options.length) % options.length);
        return;
      }
      if ((event.key === "Enter" && !event.shiftKey) || event.key === "Tab") {
        event.preventDefault();
        pick(active);
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        setClosedAt(query?.start ?? null);
        return;
      }
    }
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      onSend();
    }
  };
  const paste = (event: ClipboardEvent) => {
    const files = [...event.clipboardData.files];
    // Some programs also give a picture of the text that was copied.
    if (files.length > 0 && !event.clipboardData.types.includes("text/plain")) {
      event.preventDefault();
      draft.addFiles(files);
    }
  };
  return (
    <>
      {active ? <MentionMenu id={menuId} groups={groups} active={active} onPick={pick} /> : null}
      <div className="relative">
        <div
          ref={marks}
          aria-hidden
          className={cn(
            "pointer-events-none absolute inset-0 overflow-hidden break-words whitespace-pre-wrap text-transparent",
            LETTERS,
          )}
        >
          {pieces.map((piece) =>
            piece.mention ? (
              <mark key={piece.start} className="rounded-sm bg-accent-brand/30 text-transparent">
                {piece.text}
              </mark>
            ) : (
              piece.text
            ),
          )}
        </div>
        <textarea
          ref={inputRef}
          className={cn(
            "relative field-sizing-content block max-h-60 min-h-12 w-full resize-none bg-transparent outline-none placeholder:text-text-muted",
            LETTERS,
          )}
          aria-label={t("sessions.message")}
          aria-autocomplete="list"
          aria-controls={active ? menuId : undefined}
          aria-activedescendant={active ? mentionOptionId(menuId, active) : undefined}
          title={t("sessions.sendHint")}
          placeholder={placeholder}
          value={text}
          data-testid="sessions-composer"
          onChange={(event) => {
            draft.setText(event.target.value);
            moved(event.target);
          }}
          onSelect={(event) => moved(event.currentTarget)}
          onBlur={() => setCaret(0)}
          onScroll={(event) => {
            if (marks.current) {
              marks.current.scrollTop = event.currentTarget.scrollTop;
            }
          }}
          onKeyDown={press}
          onPaste={paste}
        />
      </div>
    </>
  );
}
