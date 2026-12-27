import { describe, expect, it } from "vitest";
import { iconOf, initialsOf } from "@/domain/project/projectIcon";

describe("projectIcon", () => {
  it("makes the letters from the name", () => {
    expect(initialsOf("Customer portal")).toBe("CP");
    expect(initialsOf("data-pipeline")).toBe("DP");
    expect(initialsOf("ação")).toBe("AÇ");
    expect(initialsOf("x")).toBe("X");
    expect(initialsOf("---")).toBe("?");
  });

  it("keeps what the person chose, and otherwise always the same", () => {
    const own = { type: "emoji", text: "🧾", color: "amber" } as const;
    expect(iconOf({ id: "a", displayName: "A", icon: own })).toBe(own);
    const made = () => iconOf({ id: "a", displayName: "Demo", icon: null });
    expect(made()).toEqual(made());
  });
});
