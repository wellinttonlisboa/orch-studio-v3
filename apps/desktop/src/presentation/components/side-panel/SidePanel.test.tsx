import { fireEvent, render, screen } from "@testing-library/react";
import { FileDiff, Info, NotebookPen } from "lucide-react";
import { beforeEach, expect, it } from "vitest";
import "@/i18n";
import { SidePanel } from "@/presentation/components/side-panel/SidePanel";
import { useWorkbenchStore } from "@/stores/workbenchStore";

const tabs = [
  { id: "details", icon: Info, label: "Details", content: () => <p>The details</p> },
  { id: "changes", icon: FileDiff, label: "Changes", count: 2, content: () => <p>The changes</p> },
  {
    id: "notes",
    icon: NotebookPen,
    label: "Notes",
    text: "Yours",
    content: () => <p>The notes</p>,
  },
];

beforeEach(() => useWorkbenchStore.setState(useWorkbenchStore.getInitialState()));

it("shows what the person picks, and keeps what they added", async () => {
  render(<SidePanel screen="card" tabs={tabs} />);
  expect(screen.getByText("The details")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("tab", { name: /Changes/ }));
  expect(screen.getByText("The changes")).toBeInTheDocument();
  fireEvent.keyDown(screen.getByRole("button", { name: "Open in the panel" }), { key: "Enter" });
  fireEvent.click(await screen.findByRole("menuitem", { name: /Notes/ }));
  expect(screen.getByText("The notes")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "Close Notes" }));
  expect(screen.queryByRole("tab", { name: "Notes" })).not.toBeInTheDocument();
  expect(screen.getByText("The details")).toBeInTheDocument();
});

it("hides, and opens again in the tab of the button", () => {
  render(<SidePanel screen="card" tabs={tabs} />);
  fireEvent.click(screen.getByRole("button", { name: "Hide the panel" }));
  expect(screen.queryByText("The details")).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "Changes" }));
  expect(screen.getByText("The changes")).toBeInTheDocument();
});
