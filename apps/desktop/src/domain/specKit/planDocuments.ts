const ORDER = ["plan.md", "research.md", "data-model.md"];
const PROOF = "quickstart.md";

/** Documents of the plan among the ones of a card, in the order to read them. */
export function planDocuments(paths: readonly string[]): string[] {
  const contracts = paths.filter((path) => path.startsWith("contracts/"));
  const known = [...ORDER, ...contracts, PROOF];
  return known.filter((path) => path === "plan.md" || paths.includes(path));
}
