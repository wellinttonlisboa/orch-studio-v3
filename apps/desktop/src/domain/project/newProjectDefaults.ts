/** What the app does by itself with a project that comes to this computer. */
export interface NewProjectDefaults {
  /** Prepares the folder of a repository that was cloned. */
  prepareAfterClone: boolean;
  /** Creates the Git repository of a folder that is prepared and has none. */
  createRepository: boolean;
}
