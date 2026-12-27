/** Something of the tracker with a name. */
export interface IssueOption {
  id: number;
  name: string;
}

/** What the issues can be narrowed by. A part that the person may not see is empty. */
export interface IssueFilters {
  kinds: IssueOption[];
  states: IssueOption[];
  versions: IssueOption[];
  people: IssueOption[];
}
