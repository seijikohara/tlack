import { beforeEach, describe, expect, test } from "bun:test";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  type CargoMetadata,
  type Component,
  createNotices,
  licenseTexts,
  linkedCrates,
  npmComponents,
} from "./third-party-licenses.ts";

const LONG_LICENSE = `Example license\n${"All rights are described here. ".repeat(10)}`.trim();
const MIT_TEMPLATE = "MIT License\n\nCopyright (c) 2026 Someone\n\nPermission is hereby granted.";

let directory: string;

beforeEach(async () => {
  directory = await mkdtemp(join(tmpdir(), "tlack-licenses-"));
});

function component(overrides: Partial<Component> = {}): Component {
  return {
    name: "example",
    version: "1.0.0",
    license: "MIT OR Apache-2.0",
    authors: ["Alice <alice@example.com>", "Bob"],
    repository: "https://example.com/example",
    directory,
    ...overrides,
  };
}

function crate(name: string, source: string | null = "registry"): CargoMetadata["packages"][0] {
  return {
    id: name,
    name,
    version: "1.0.0",
    license: "MIT",
    authors: [],
    repository: null,
    source,
    manifest_path: `/crates/${name}/Cargo.toml`,
  };
}

describe("linkedCrates", () => {
  test("follows only normal dependencies and leaves out the application", () => {
    const metadata: CargoMetadata = {
      packages: ["zebra", "apple", "builder"]
        .map((name) => crate(name))
        .concat(crate("tlack", null)),
      resolve: {
        root: "tlack",
        nodes: [
          {
            id: "tlack",
            deps: [
              { pkg: "zebra", dep_kinds: [{ kind: null }] },
              { pkg: "builder", dep_kinds: [{ kind: "build" }] },
            ],
          },
          { id: "zebra", deps: [{ pkg: "apple", dep_kinds: [{ kind: "dev" }, { kind: null }] }] },
          { id: "apple", deps: [{ pkg: "zebra", dep_kinds: [{ kind: null }] }] },
          { id: "builder", deps: [] },
        ],
      },
    };

    const crates = linkedCrates(metadata);

    expect(crates.map(({ name }) => name)).toEqual(["apple", "zebra"]);
    expect(crates[0]?.directory).toBe("/crates/apple");
  });
});

describe("npmComponents", () => {
  test("describes the dependencies in package.json, not the development dependencies", async () => {
    await writeFile(
      join(directory, "package.json"),
      JSON.stringify({ dependencies: { "@scope/lib": "1.2.3" }, devDependencies: { tool: "1" } }),
    );
    const library = join(directory, "node_modules", "@scope", "lib");
    await mkdir(library, { recursive: true });
    await writeFile(
      join(library, "package.json"),
      JSON.stringify({
        name: "@scope/lib",
        version: "1.2.3",
        license: "MIT",
        repository: { url: "git+https://example.com/lib.git" },
      }),
    );

    expect(await npmComponents(directory)).toEqual([
      {
        name: "@scope/lib",
        version: "1.2.3",
        license: "MIT",
        authors: [],
        repository: "https://example.com/lib.git",
        directory: library,
      },
    ]);
  });
});

describe("licenseTexts", () => {
  test("returns the text of every license file in the package", async () => {
    await writeFile(join(directory, "LICENSE-MIT"), `${LONG_LICENSE}\n`);
    await writeFile(join(directory, "NOTICE"), `Notice\n${LONG_LICENSE}`);
    await writeFile(join(directory, "README.md"), LONG_LICENSE);

    const texts = await licenseTexts(component(), [], MIT_TEMPLATE);

    expect(texts).toEqual([LONG_LICENSE, `Notice\n${LONG_LICENSE}`]);
  });

  test("ignores a file that contains only the path of a license", async () => {
    await writeFile(join(directory, "LICENSE"), "../LICENSE");

    const texts = await licenseTexts(component(), [], MIT_TEMPLATE);

    expect(texts).toEqual([
      "MIT License\n\nCopyright (c) Alice, Bob\n\nPermission is hereby granted.",
    ]);
  });

  test("names the contributors when a package has no authors", async () => {
    const texts = await licenseTexts(component({ authors: [] }), [], MIT_TEMPLATE);

    expect(texts[0]).toContain("Copyright (c) The example contributors");
  });

  test("reads the text of the related package that carries it", async () => {
    const related = await mkdtemp(join(tmpdir(), "tlack-related-"));
    await writeFile(join(related, "LICENSE"), LONG_LICENSE);
    const selectors = component({ name: "selectors", license: "MPL-2.0" });
    const cssparser = component({ name: "cssparser", license: "MPL-2.0", directory: related });

    const texts = await licenseTexts(selectors, [selectors, cssparser], MIT_TEMPLATE);

    expect(texts).toEqual([LONG_LICENSE]);
  });

  test("rejects a package without a license text", async () => {
    const unknown = component({ license: "BSD-3-Clause" });

    await expect(licenseTexts(unknown, [unknown], MIT_TEMPLATE)).rejects.toThrow(
      "example 1.0.0 (BSD-3-Clause) contains no license text",
    );
  });
});

describe("createNotices", () => {
  test("lists each package with its license, source, and texts", async () => {
    await writeFile(join(directory, "LICENSE-A"), `A ${LONG_LICENSE}`);
    await writeFile(join(directory, "LICENSE-B"), `B ${LONG_LICENSE}`);

    const notices = await createNotices([component({ license: null })], MIT_TEMPLATE);

    expect(notices).toStartWith("Tlack contains the following third-party software.\n");
    expect(notices).toContain(
      `example 1.0.0\nLicense: see the license text\nSource: https://example.com/example\n\nA ${LONG_LICENSE}\n\nB ${LONG_LICENSE}\n`,
    );
  });
});
