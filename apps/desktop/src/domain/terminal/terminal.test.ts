import { describe, expect, it } from "vitest";
import {
  type Terminal,
  terminalFolder,
  terminalsOf,
  terminalTitle,
} from "@/domain/terminal/terminal";

const terminal = (own: Partial<Terminal>): Terminal => ({
  id: "terminal-1",
  place: { type: "project", projectId: "p" },
  folder: "/work/portal",
  action: null,
  shell: "zsh",
  program: null,
  ended: false,
  exitCode: null,
  ...own,
});

describe("terminal", () => {
  it("shows the ones of the open project and of no project", () => {
    const card = terminal({ id: "c", place: { type: "card", projectId: "p", cardId: "1" } });
    const other = terminal({ id: "o", place: { type: "project", projectId: "other" } });
    const home = terminal({ id: "h", place: { type: "home" } });
    expect(terminalsOf([card, other, home], "p")).toEqual([card, home]);
    expect(terminalsOf([card, other, home], null)).toEqual([home]);
  });

  it("is called by what works in it, and by its folder", () => {
    expect(terminalTitle(terminal({ program: "pnpm dev" }))).toBe("pnpm dev");
    expect(terminalTitle(terminal({}))).toBe("zsh");
    expect(terminalFolder(terminal({}))).toBe("portal");
    expect(terminalFolder(terminal({ folder: "C:\\work\\portal" }))).toBe("portal");
    expect(terminalFolder(terminal({ place: { type: "home" } }))).toBe("~");
  });
});
