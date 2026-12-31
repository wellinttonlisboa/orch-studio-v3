import { type KeyboardEvent, useLayoutEffect, useRef } from "react";
import { piecesOf } from "@/domain/agentSession/mention";
import { cn } from "@/presentation/lib/cn";

type ChatComposerFieldProps = {
  value: string;
  tokens: string[];
  caret: number;
  placeholder: string;
  onValue: (value: string, caret: number) => void;
  onKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;
  fieldRef: { current: HTMLDivElement | null };
};

function plainOf(node: HTMLElement): string {
  return (node.textContent ?? "").replace(/\n$/, "");
}

function caretOf(node: HTMLElement): number {
  const selection = window.getSelection();
  if (!selection || selection.rangeCount === 0) {
    return plainOf(node).length;
  }
  const range = selection.getRangeAt(0);
  const before = range.cloneRange();
  before.selectNodeContents(node);
  before.setEnd(range.endContainer, range.endOffset);
  return before.toString().length;
}

function placeCaret(node: HTMLElement, caret: number) {
  const selection = window.getSelection();
  if (!selection) {
    return;
  }
  const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
  let left = caret;
  let current = walker.nextNode();
  while (current) {
    const length = current.textContent?.length ?? 0;
    if (left <= length) {
      const range = document.createRange();
      range.setStart(current, left);
      range.collapse(true);
      selection.removeAllRanges();
      selection.addRange(range);
      return;
    }
    left -= length;
    current = walker.nextNode();
  }
  const range = document.createRange();
  range.selectNodeContents(node);
  range.collapse(false);
  selection.removeAllRanges();
  selection.addRange(range);
}

function write(node: HTMLElement, value: string, tokens: string[]) {
  node.replaceChildren();
  for (const piece of piecesOf(value, tokens)) {
    if (piece.mention) {
      const chip = document.createElement("span");
      chip.dataset.testid = "chat-ide-mention-chip";
      chip.className =
        "mx-px inline-flex items-center rounded-[4px] bg-accent-muted px-1.5 font-mono text-[11px] font-semibold text-accent-brand";
      chip.contentEditable = "false";
      chip.textContent = piece.text;
      node.append(chip);
    } else {
      node.append(document.createTextNode(piece.text));
    }
  }
}

/** Composer field that paints inserted mentions as chips. */
export function ChatComposerField({
  value,
  tokens,
  caret,
  placeholder,
  onValue,
  onKeyDown,
  fieldRef,
}: ChatComposerFieldProps) {
  const local = useRef<HTMLDivElement | null>(null);
  const typing = useRef(false);

  useLayoutEffect(() => {
    const node = local.current;
    if (!node) {
      return;
    }
    if (typing.current && plainOf(node) === value) {
      typing.current = false;
      return;
    }
    typing.current = false;
    if (plainOf(node) === value && node.querySelector("[data-testid='chat-ide-mention-chip']")) {
      const chips = [...node.querySelectorAll("[data-testid='chat-ide-mention-chip']")].map(
        (own) => own.textContent ?? "",
      );
      if (tokens.every((token) => !value.includes(token) || chips.includes(token))) {
        return;
      }
    }
    if (plainOf(node) === value && tokens.every((token) => !value.includes(token))) {
      return;
    }
    write(node, value, tokens);
    if (document.activeElement === node) {
      placeCaret(node, caret);
    }
  }, [caret, tokens, value]);

  return (
    // biome-ignore lint/a11y/useSemanticElements: a textarea cannot paint an inline mention chip
    <div
      ref={(node) => {
        local.current = node;
        fieldRef.current = node;
      }}
      role="textbox"
      tabIndex={0}
      aria-multiline="true"
      aria-label={placeholder}
      data-testid="chat-ide-input"
      data-placeholder={placeholder}
      contentEditable
      suppressContentEditableWarning
      className={cn(
        "mb-1.5 min-h-8 w-full text-[12px] leading-5 text-text-primary outline-none",
        "empty:before:text-text-muted empty:before:content-[attr(data-placeholder)]",
      )}
      onInput={(event) => {
        typing.current = true;
        const node = event.currentTarget;
        onValue(plainOf(node), caretOf(node));
      }}
      onKeyUp={(event) => onValue(plainOf(event.currentTarget), caretOf(event.currentTarget))}
      onClick={(event) => onValue(plainOf(event.currentTarget), caretOf(event.currentTarget))}
      onKeyDown={onKeyDown}
    />
  );
}
