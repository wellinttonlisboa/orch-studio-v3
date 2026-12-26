import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import en from "@/i18n/locales/en.json";

const folder = resolve(process.cwd(), "../../crates/orch-infrastructure/src/mcp/catalog/entries");

/** The backend ships ids; the words of every one of them live here. */
describe("words of the recommended MCP servers", () => {
  it.each(readdirSync(folder))("%s", (file) => {
    const [server = "", ...inputs] = readFileSync(resolve(folder, file), "utf8").split(
      "[[inputs]]",
    );
    const read = (text: string, key: string) =>
      text.match(new RegExp(`^${key} = "(.*)"$`, "m"))?.[1];
    const id = read(server, "id");
    const keys = [
      `mcp.catalog.${id}`,
      `mcp.category.${read(server, "category")}`,
      ...inputs.map((input) => `mcp.catalogInput.${id}.${read(input, "id")}`),
    ];
    expect(Object.keys(en)).toEqual(expect.arrayContaining(keys));
  });
});
