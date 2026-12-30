import { describe, expect, it } from "vitest";
import { shortCardId } from "@/domain/initiative/shortCardId";

describe("shortCardId", () => {
  it("derives a short display id from the project name and the card stamp", () => {
    expect(shortCardId("sansys-shared", "card-1798673797687")).toBe("SS-87");
    expect(shortCardId("sansys-pay", null)).toBeNull();
  });
});
