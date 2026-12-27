import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

// Without global test functions the library does not unmount screens by itself, and one that is
// still working when its file ends fails the whole run.
afterEach(cleanup);
