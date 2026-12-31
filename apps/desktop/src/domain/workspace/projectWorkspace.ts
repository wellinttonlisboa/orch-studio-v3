/** A named group of projects that can share an initiative. */
export interface ProjectWorkspace {
  id: string;
  name: string;
  projectIds: string[];
}
