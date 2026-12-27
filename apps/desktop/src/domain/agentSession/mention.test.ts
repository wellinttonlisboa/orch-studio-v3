import { describe, expect, it } from "vitest";
import { linesOfPiece } from "@/domain/agentSession/attachment";
import { mentionAt, piecesOf } from "@/domain/agentSession/mention";

describe("mentionAt", () => {
  it("only sees a sign that begins a word", () => {
    expect(mentionAt("see @filt", 9)).toEqual({ sign: "@", words: "filt", start: 4 });
    expect(mentionAt("/rev", 4)).toEqual({ sign: "/", words: "rev", start: 0 });
    expect(mentionAt("see @filt now", 9)?.words).toBe("filt");
    expect(mentionAt("me@example.com", 14)).toBeNull();
    expect(mentionAt("src/app", 7)).toBeNull();
  });
});

describe("piecesOf", () => {
  const mentions = (text: string, tokens: string[]) =>
    piecesOf(text, tokens)
      .filter((own) => own.mention)
      .map((own) => own.text);

  it("does not take a longer name for a shorter one", () => {
    expect(mentions("@a.ts and @a.tsx.", ["@a.ts", "@a.tsx"])).toEqual(["@a.ts", "@a.tsx"]);
    expect(mentions("@a.tsx", ["@a.ts"])).toEqual([]);
    expect(mentions("read @a.ts, then @a.ts.", ["@a.ts"])).toHaveLength(2);
  });

  it("keeps the whole text", () => {
    const text = "see @a.ts\nnow";
    expect(
      piecesOf(text, ["@a.ts"])
        .map((own) => own.text)
        .join(""),
    ).toBe(text);
  });
});

describe("linesOfPiece", () => {
  it("counts from one, and not the line where it ends", () => {
    const text = "one\ntwo\nthree\n";
    expect(linesOfPiece(text, 4, 7)).toEqual([2, 2]);
    expect(linesOfPiece(text, 0, 8)).toEqual([1, 2]);
  });
});
