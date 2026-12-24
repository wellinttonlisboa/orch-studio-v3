import { describe, expect, it } from "vitest";
import { terminalScopeForDisplay, terminalScopeFromFeatureScope } from "./terminalApiScope";

describe("terminalApiScope", () => {
  it("maps global feature scope to generic API scope", () => {
    expect(terminalScopeFromFeatureScope("global")).toBe("generic");
    expect(terminalScopeFromFeatureScope("project")).toBe("project");
  });

  it("maps generic API scope to global display bucket", () => {
    expect(terminalScopeForDisplay("generic")).toBe("global");
    expect(terminalScopeForDisplay("project")).toBe("project");
    expect(terminalScopeForDisplay("card")).toBe("card");
  });
});
