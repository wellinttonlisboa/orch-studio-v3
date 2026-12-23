/** Registered project summary. */
export interface Project {
  /** Stable project id. */
  id: string;
  /** User-visible name. */
  displayName: string;
  /** Absolute or user-relative workspace root. */
  path: string;
}
