import type { CardWorkStage } from "@/domain/board/cardStage";

/** Color of each stage where many are drawn together. Its name is always told too. */
export const STAGE_TONE: Record<CardWorkStage, string> = {
  specify: "bg-accent-brand",
  analysis: "bg-status-blue",
  test_design: "bg-sky-400",
  tasks: "bg-indigo-400",
  prompts: "bg-fuchsia-400",
  implement: "bg-status-amber",
  review: "bg-cyan-400",
  verdict: "bg-teal-400",
  release: "bg-status-emerald",
};
