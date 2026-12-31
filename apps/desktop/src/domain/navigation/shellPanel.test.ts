import { describe, expect, it } from "vitest";
import {
  hrefAfterClosingTopPanel,
  openStackedPanelCount,
  shellPanelsFromLocation,
} from "@/domain/navigation/shellPanel";

describe("shellPanelsFromLocation", () => {
  it("opens Mission Control, Needs you, Registry, and Initiatives as pages", () => {
    expect(shellPanelsFromLocation({ pathname: "/mission-control", search: {} })[0]?.kind).toBe(
      "page",
    );
    expect(shellPanelsFromLocation({ pathname: "/needs-you", search: {} })[0]?.kind).toBe("page");
    expect(shellPanelsFromLocation({ pathname: "/registry", search: {} })[0]?.kind).toBe("page");
    expect(shellPanelsFromLocation({ pathname: "/initiatives", search: {} })[0]?.kind).toBe("page");
  });

  it("keeps the card list beside the Chat IDE and the card journey", () => {
    const chat = shellPanelsFromLocation({
      pathname: "/board/card-1",
      search: { view: "chat" },
    });
    const journey = shellPanelsFromLocation({ pathname: "/board/card-1", search: {} });
    expect(chat.map((panel) => panel.kind)).toEqual(["cardList", "card"]);
    expect(journey.map((panel) => panel.kind)).toEqual(["cardList", "journey"]);
    expect(chat[1]?.cardId).toBe("card-1");
  });

  it("stacks a file panel on top of the card", () => {
    const panels = shellPanelsFromLocation({
      pathname: "/file",
      search: { card: "card-1", path: "src/a.ts" },
    });
    expect(panels.map((panel) => panel.kind)).toEqual(["cardList", "card", "file"]);
    expect(hrefAfterClosingTopPanel(panels)).toBe("/board/card-1?view=chat");
    expect(openStackedPanelCount(panels)).toBe(3);
  });
});
