import { describe, expect, it } from "vitest";
import { resolveTheme } from "@/stores/uiStore";

describe("resolveTheme", () => {
  it("follows system preference", () => {
    expect(resolveTheme("system", true)).toBe("dark");
    expect(resolveTheme("system", false)).toBe("light");
  });

  it("honours explicit preference", () => {
    expect(resolveTheme("light", true)).toBe("light");
    expect(resolveTheme("dark", false)).toBe("dark");
  });
});
