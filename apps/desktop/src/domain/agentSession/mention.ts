/** What a person is writing after an `@` or a `/`. */
export type MentionQuery = { sign: "@" | "/"; words: string; start: number };

/** Looks at the last word before the caret. */
export function mentionAt(text: string, caret: number): MentionQuery | null {
  const found = /(?:^|\s)([@/])([^\s@]*)$/.exec(text.slice(0, caret));
  if (!found) {
    return null;
  }
  const [, sign, words = ""] = found;
  return { sign: sign as "@" | "/", words, start: caret - words.length - 1 };
}

/** What may follow a mention without being a part of the name. */
const ENDS = /^(?![\p{L}\p{N}_/-])(?!\.[\p{L}\p{N}])/u;

export type TextPiece = { text: string; mention: boolean; start: number };

/** Cuts a text where it mentions something. */
export function piecesOf(text: string, tokens: string[]): TextPiece[] {
  const longest = tokens.toSorted((left, right) => right.length - left.length);
  const pieces: TextPiece[] = [];
  let plain = 0;
  let place = 0;
  while (place < text.length) {
    const token = longest.find(
      (own) => text.startsWith(own, place) && ENDS.test(text.slice(place + own.length)),
    );
    if (!token) {
      place += 1;
      continue;
    }
    if (place > plain) {
      pieces.push({ text: text.slice(plain, place), mention: false, start: plain });
    }
    pieces.push({ text: token, mention: true, start: place });
    place += token.length;
    plain = place;
  }
  if (plain < text.length) {
    pieces.push({ text: text.slice(plain), mention: false, start: plain });
  }
  return pieces;
}
