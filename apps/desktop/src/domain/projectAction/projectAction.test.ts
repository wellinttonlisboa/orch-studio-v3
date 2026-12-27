import { describe, expect, it } from "vitest";
import {
  mainAction,
  newAction,
  type ProjectAction,
  waitingForCopies,
} from "@/domain/projectAction/projectAction";

const action = (id: string, own: Partial<ProjectAction> = {}): ProjectAction => ({
  id,
  owner: "team",
  name: id,
  command: id,
  icon: "play",
  shortcut: null,
  main: false,
  onNewCopy: false,
  trusted: true,
  ...own,
});

describe("projectAction", () => {
  it("prefers the main one of the person, and always has one", () => {
    const team = action("dev", { main: true });
    const mine = action("log", { main: true, owner: "person" });
    expect(mainAction([action("test"), team, mine])).toBe(mine);
    expect(mainAction([action("test"), team])).toBe(team);
    expect(mainAction([action("test")])?.id).toBe("test");
    expect(mainAction([])).toBeNull();
  });

  it("begins with a free shortcut, and as the main one when it is the first", () => {
    expect(newAction("a", [])).toMatchObject({ shortcut: 1, main: true });
    const others = [action("b", { shortcut: 1 }), action("c", { shortcut: 3 })];
    expect(newAction("a", others)).toMatchObject({ shortcut: 2, main: false });
  });

  it("finds what waits for a person before a copy", () => {
    const install = action("install", { onNewCopy: true, trusted: false });
    const all = [install, action("ready", { onNewCopy: true }), action("x", { trusted: false })];
    expect(waitingForCopies(all)).toEqual([install]);
  });
});
