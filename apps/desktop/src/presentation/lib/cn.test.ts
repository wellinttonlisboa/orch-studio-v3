import { describe, expect, it } from "vitest";
import { cn } from "@/presentation/lib/cn";

describe("cn", () => {
  it("merges tailwind classes with last-wins semantics", () => {
    expect(cn("px-2", "px-4")).toBe("px-4");
  });

  it("handles conditional fragments", () => {
    expect(cn("base", false && "hidden", "text-sm")).toBe("base text-sm");
  });
});
