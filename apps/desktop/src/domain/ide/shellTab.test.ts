import { describe, expect, it } from "vitest";
import { shellTabFromLocation } from "@/domain/ide/shellTab";

describe("shellTabFromLocation", () => {
  it("opens Mission Control, Needs you, Registry, and Initiatives as tabs", () => {
    expect(shellTabFromLocation({ pathname: "/mission-control", search: {} }).kind).toBe(
      "missionControl",
    );
    expect(shellTabFromLocation({ pathname: "/needs-you", search: {} }).kind).toBe("needsYou");
    expect(shellTabFromLocation({ pathname: "/registry", search: {} }).kind).toBe("registry");
    expect(shellTabFromLocation({ pathname: "/initiatives", search: {} }).kind).toBe("initiatives");
  });

  it("keeps the Chat IDE and the card journey as distinct tabs", () => {
    const chat = shellTabFromLocation({
      pathname: "/board/card-1",
      search: { view: "chat" },
    });
    const journey = shellTabFromLocation({ pathname: "/board/card-1", search: {} });
    expect(chat.kind).toBe("agent");
    expect(journey.kind).toBe("journey");
    expect(chat.cardId).toBe("card-1");
  });
});
