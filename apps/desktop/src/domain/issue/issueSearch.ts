/** Which issues to show; the values are tokens of the API or ids of the tracker. */
export interface IssueSearch {
  /** Part of the title, or the number. */
  text: string;
  /** `open`, `closed`, `any`, or an id. */
  state: string;
  /** `me`, `nobody`, or an id. Empty for anybody. */
  person: string;
  /** An id, or empty. */
  kind: string;
  /** An id, or empty. */
  version: string;
  /** From zero. */
  page: number;
}

export const FIRST_SEARCH: IssueSearch = {
  text: "",
  state: "open",
  person: "",
  kind: "",
  version: "",
  page: 0,
};

/** Whether anything narrows the list. */
export function isNarrowed(search: IssueSearch): boolean {
  return (
    search.text.trim() !== "" ||
    search.state !== FIRST_SEARCH.state ||
    [search.person, search.kind, search.version].some((own) => own !== "")
  );
}
