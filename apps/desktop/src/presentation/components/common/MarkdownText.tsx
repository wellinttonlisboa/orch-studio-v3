import type { ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

/** Bold, code, and links inside a line. A link shows its text: nothing here leaves the app. */
function inline(text: string): ReactNode[] {
  const parts = text.split(/(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\([^)]+\))/g);
  return parts.map((part, place) => {
    const key = `${place}-${part}`;
    if (/^\*\*[^*]+\*\*$/.test(part)) {
      return (
        <strong key={key} className="font-semibold">
          {part.slice(2, -2)}
        </strong>
      );
    }
    if (/^`[^`]+`$/.test(part)) {
      return (
        <code
          key={key}
          className="rounded bg-surface-interactive px-1 py-px font-mono text-[0.9em]"
        >
          {part.slice(1, -1)}
        </code>
      );
    }
    return /^\[[^\]]+\]\(/.test(part) ? part.slice(1, part.indexOf("](")) : part;
  });
}

type Block = { type: "code" | "heading" | "list" | "ordered" | "text"; lines: string[] };

const BULLET = /^\s*[-*+]\s+/;
const NUMBER = /^\s*\d+[.)]\s+/;
const HEADING = /^#{1,6}\s+/;

function blocks(text: string): Block[] {
  const found: Block[] = [];
  let code: Block | null = null;
  let open = false;
  for (const line of text.split("\n")) {
    if (line.trimStart().startsWith("```")) {
      code = code ? null : { type: "code", lines: [] };
      if (code) {
        found.push(code);
      }
      open = false;
      continue;
    }
    if (code) {
      code.lines.push(line);
      continue;
    }
    if (!line.trim()) {
      open = false;
      continue;
    }
    const type = HEADING.test(line)
      ? "heading"
      : BULLET.test(line)
        ? "list"
        : NUMBER.test(line)
          ? "ordered"
          : "text";
    const last = found.at(-1);
    const own = line.replace(HEADING, "").replace(BULLET, "").replace(NUMBER, "");
    if (open && last && type !== "heading" && last.type === type) {
      last.lines.push(own);
    } else if (open && last && type === "text" && last.type !== "heading") {
      // A line that goes on from the item above.
      last.lines.push(`${last.lines.pop() ?? ""} ${own.trim()}`);
    } else {
      found.push({ type, lines: [own] });
    }
    open = true;
  }
  return found;
}

/** The part of Markdown that agents write, without ever reading HTML. */
export function MarkdownText({ text, className }: { text: string; className?: string }) {
  return (
    <div className={cn("space-y-2 break-words", className)}>
      {blocks(text).map((block, place) => {
        const key = `${place}-${block.type}`;
        const items = block.lines.map((line, row) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: the text comes whole, and items may repeat
          <li key={row}>{inline(line)}</li>
        ));
        switch (block.type) {
          case "code":
            return (
              <pre
                key={key}
                className="overflow-x-auto rounded-md border border-border-hairline bg-surface-docked p-2.5 font-mono text-xs"
              >
                {block.lines.join("\n")}
              </pre>
            );
          case "heading":
            return (
              <p key={key} className="pt-1 font-semibold">
                {inline(block.lines.join(" "))}
              </p>
            );
          case "list":
            return (
              <ul key={key} className="list-disc space-y-1 pl-5">
                {items}
              </ul>
            );
          case "ordered":
            return (
              <ol key={key} className="list-decimal space-y-1 pl-5">
                {items}
              </ol>
            );
          default:
            return (
              <p key={key} className="whitespace-pre-wrap">
                {inline(block.lines.join("\n"))}
              </p>
            );
        }
      })}
    </div>
  );
}
