import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from "@/presentation/components/ui/empty";

describe("Empty", () => {
  it("renders title, description, and content slots", () => {
    render(
      <Empty>
        <EmptyHeader>
          <EmptyTitle>No projects</EmptyTitle>
          <EmptyDescription>Add a project to get started.</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <button type="button">Register</button>
        </EmptyContent>
      </Empty>,
    );
    expect(screen.getByText("No projects")).toBeInTheDocument();
    expect(screen.getByText("Add a project to get started.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Register" })).toBeInTheDocument();
    expect(document.querySelector("[data-slot='empty']")).toBeTruthy();
  });
});
