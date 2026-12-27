/** What the app finds by itself when the message goes. */
export type Mentioned =
  | { type: "file"; path: string; lines: [number, number] | null }
  | { type: "folder"; path: string }
  | { type: "card"; id: string; title: string }
  | { type: "issue"; number: number; title: string }
  | { type: "skill"; slug: string };

/** What came with a message. */
export type MessageAttachment =
  | Mentioned
  | { type: "image"; id: string; name: string }
  /** A text from outside the project. From a terminal it has no name. */
  | { type: "text"; name: string; terminal: boolean; lines: number };

/** What goes with a message. */
export type NewAttachment =
  | Mentioned
  /** `data` is a `data:` address with the picture. */
  | { type: "image"; name: string; data: string }
  | { type: "text"; name: string; terminal: boolean; text: string };

/** What a person sends. */
export type NewMessage = { content: string; attachments: NewAttachment[] };

/** The same thing twice has the same key. */
export function attachmentKey(own: NewAttachment): string {
  switch (own.type) {
    case "file":
      return `file:${own.path}:${own.lines?.join("-") ?? ""}`;
    case "folder":
      return `folder:${own.path}`;
    case "card":
      return `card:${own.id}`;
    case "issue":
      return `issue:${own.number}`;
    case "skill":
      return `skill:${own.slug}`;
    case "image":
      return `image:${own.name}:${own.data}`;
    case "text":
      return `text:${own.name}:${own.text}`;
  }
}

/** The file whose content would go to the service of the agent. */
export function fileNameOf(own: NewAttachment): string | null {
  if (own.type === "file") {
    return own.path;
  }
  return own.type === "text" && !own.terminal ? own.name : null;
}

export function countLines(text: string): number {
  return text === "" ? 0 : text.replace(/\n$/, "").split("\n").length;
}

/** First and last line of a piece of a text, counted from one. */
export function linesOfPiece(text: string, start: number, end: number): [number, number] {
  const line = (place: number) => text.slice(0, place).split("\n").length;
  // A piece that ends where a line begins does not have that line.
  const last = end > start && text[end - 1] === "\n" ? end - 1 : end;
  return [line(start), line(last)];
}
