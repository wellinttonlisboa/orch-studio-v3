import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";

describe("Alert", () => {
  it("renders as an accessible alert", () => {
    render(
      <Alert>
        <AlertTitle>Status</AlertTitle>
        <AlertDescription>All checks passed.</AlertDescription>
      </Alert>,
    );
    expect(screen.getByRole("alert")).toBeInTheDocument();
    expect(screen.getByText("Status")).toBeInTheDocument();
  });
});
