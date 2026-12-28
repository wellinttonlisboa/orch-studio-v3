import { expect, it } from "vitest";
import { folderInside, folderName, repositoryName } from "@/domain/project/folderName";

it("takes the name from the end of a path, in any system", () => {
  expect(folderName("/Users/ana/code/web shop/")).toBe("web shop");
  expect(folderName("C:\\code\\shop")).toBe("shop");
  expect(folderName("/")).toBe("");
});

it("knows the folder of a repository from any way to write it", () => {
  for (const own of [
    "acme/web-shop",
    "https://github.com/acme/web-shop.git",
    "https://github.com/acme/web-shop/",
    "git@github.com:acme/web-shop.git",
  ]) {
    expect(repositoryName(own)).toBe("web-shop");
  }
  expect(repositoryName("acme")).toBeNull();
  expect(repositoryName("https://gitlab.com/acme/shop")).toBeNull();
});

it("puts a folder inside of another", () => {
  expect(folderInside("/code/", "shop")).toBe("/code/shop");
  expect(folderInside("C:\\code", "shop")).toBe("C:\\code\\shop");
  expect(folderInside("/", "shop")).toBe("/shop");
});
