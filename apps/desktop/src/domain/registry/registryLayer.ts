/** Git registry layer. Project overrides are local. */
export type RegistryLayer = "organization" | "user" | "workspace";

/** Origin of an effective item. */
export type ItemOrigin = "project" | RegistryLayer;
