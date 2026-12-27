import { act, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import { NO_CHOICE } from "@/domain/agentProfile/stageAgents";
import type { AgentQuestion } from "@/domain/flow/flowTypes";
import { RefinementPanel } from "@/presentation/features/card-journey/refinement/RefinementPanel";

const answer = vi.fn();
const startRun = vi.fn();

vi.mock("@/application/useCases/flow/useAnswerCardAgentQuestion", () => ({
  useAnswerCardAgentQuestion: () => ({ mutate: answer, isPending: false }),
}));
vi.mock("@/application/useCases/cardOrchestration/useStartCardRun", () => ({
  useStartCardRun: () => ({ mutate: startRun, isPending: false }),
}));

function question(id: string, given: string | null = null, labels = ["One", "Two"]): AgentQuestion {
  return {
    id,
    cardId: "c",
    prompt: `Question ${id}?`,
    choices: labels.map((label, place) => ({ id: `opt-${place}`, label })),
    blocking: true,
    status: given === null ? "open" : "answered",
    answer: given,
  };
}

function Panel({ questions, first }: { questions: AgentQuestion[]; first: string | null }) {
  const [current, setCurrent] = useState(first);
  return (
    <RefinementPanel
      projectId="p"
      cardId="c"
      questions={questions}
      currentId={current}
      onGoTo={setCurrent}
      running={false}
      once={NO_CHOICE}
      onWatch={vi.fn()}
    />
  );
}

/** Answers the last question as the server would. */
function saveLast() {
  act(() => answer.mock.lastCall?.[1].onSuccess());
}

describe("RefinementPanel", () => {
  beforeEach(() => vi.clearAllMocks());

  it("answers with the keyboard and goes to the next open question", async () => {
    render(<Panel questions={[question("a"), question("b", "One"), question("c")]} first="a" />);
    expect(screen.getByTestId("refinement-option-opt-0")).toHaveAttribute("aria-checked", "true");
    fireEvent.keyDown(document.body, { key: "2" });
    fireEvent.keyDown(document.body, { key: "Enter" });
    expect(answer.mock.lastCall?.[0]).toEqual({ questionId: "a", answer: "Two" });
    saveLast();
    expect(await screen.findByText("Question c?")).toBeVisible();
  });

  it("takes an answer in the person's own words", () => {
    render(<Panel questions={[question("a")]} first="a" />);
    fireEvent.click(screen.getByTestId("refinement-option-other"));
    expect(screen.getByTestId("refinement-submit-answer")).toBeDisabled();
    const text = screen.getByTestId("refinement-written-answer");
    fireEvent.change(text, { target: { value: " 2 of them " } });
    // Keys typed in the text are text, not choices.
    fireEvent.keyDown(text, { key: "2" });
    fireEvent.keyDown(text, { key: "Enter", ctrlKey: true });
    expect(answer.mock.lastCall?.[0]).toEqual({ questionId: "a", answer: "2 of them" });
  });

  it("shows the answers to check, and lets one change before the spec is written", () => {
    render(<Panel questions={[question("a", "Two")]} first={null} />);
    expect(screen.getByTestId("refinement-answers")).toHaveTextContent("Two");
    fireEvent.click(screen.getByTestId("refinement-run-agent"));
    expect(startRun.mock.lastCall?.[0]).toMatchObject({ stage: "specify" });
    fireEvent.click(screen.getByRole("button", { name: "Change answer" }));
    expect(screen.getByTestId("refinement-option-opt-1")).toHaveAttribute("aria-checked", "true");
    fireEvent.click(screen.getByTestId("refinement-option-opt-0"));
    fireEvent.click(screen.getByTestId("refinement-submit-answer"));
    expect(answer.mock.lastCall?.[0]).toEqual({ questionId: "a", answer: "One" });
  });
});
