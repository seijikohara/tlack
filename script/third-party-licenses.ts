// Prints the license texts of all packages that the application contains.
//
// Usage: bun script/third-party-licenses.ts <Rust target>...
//
// The licenses of the dependencies require that a binary release includes their notices.
import { readdir, readFile } from "node:fs/promises";
import { dirname, join } from "node:path";

const ROOT_DIRECTORY = dirname(import.meta.dir);

const LICENSE_FILE = /^(licen[sc]e|copying|notice|unlicense)/i;

/** Some packages contain only the path of a license file that is not in the package. */
const SHORTEST_LICENSE = 200;

/** Packages without a license file, and a package of the same authors that has the text. */
const RELATED_PACKAGES: ReadonlyMap<string, string> = new Map([
  ["alloc-stdlib", "alloc-no-stdlib"],
  ["selectors", "cssparser"],
]);

const SEPARATOR = "=".repeat(80);

/** A third-party package that the application contains. */
export interface Component {
  name: string;
  version: string;
  license: string | null;
  authors: string[];
  repository: string | null;
  directory: string;
}

/** The part of the output of `cargo metadata` that this script reads. */
export interface CargoMetadata {
  packages: {
    id: string;
    name: string;
    version: string;
    license: string | null;
    authors: string[];
    repository: string | null;
    source: string | null;
    manifest_path: string;
  }[];
  resolve: {
    root: string;
    nodes: { id: string; deps: { pkg: string; dep_kinds: { kind: string | null }[] }[] }[];
  };
}

/**
 * Returns the crates that the application links. Build scripts and tests are not part of the
 * application, so the walk follows only normal dependencies.
 */
export function linkedCrates(metadata: CargoMetadata): Component[] {
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const visited = new Set<string>();
  const pending = [metadata.resolve.root];
  for (let id = pending.pop(); id !== undefined; id = pending.pop()) {
    if (visited.has(id)) {
      continue;
    }
    visited.add(id);
    for (const dependency of nodes.get(id)?.deps ?? []) {
      if (dependency.dep_kinds.some(({ kind }) => kind === null)) {
        pending.push(dependency.pkg);
      }
    }
  }
  return metadata.packages
    .filter(({ id, source }) => visited.has(id) && source !== null)
    .map(({ name, version, license, authors, repository, manifest_path }) => ({
      name,
      version,
      license,
      authors,
      repository,
      directory: dirname(manifest_path),
    }))
    .sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
}

/** Returns the npm packages that the injected script can contain. */
export async function npmComponents(root: string): Promise<Component[]> {
  const readPackage = async (directory: string) =>
    JSON.parse(await readFile(join(directory, "package.json"), "utf8"));
  const { dependencies = {} } = await readPackage(root);
  return Promise.all(
    Object.keys(dependencies).map(async (name) => {
      const directory = join(root, "node_modules", ...name.split("/"));
      const { version, license, repository } = await readPackage(directory);
      return {
        name,
        version,
        license: license ?? null,
        authors: [],
        repository: repository?.url?.replace(/^git\+/, "") ?? null,
        directory,
      };
    }),
  );
}

async function readLicenseFiles(directory: string): Promise<string[]> {
  const entries = await readdir(directory, { withFileTypes: true });
  const files = entries.filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name));
  const names = files.map(({ name }) => name).sort();
  const texts = await Promise.all(names.map((name) => readFile(join(directory, name), "utf8")));
  return texts.map((text) => text.trim()).filter((text) => text.length >= SHORTEST_LICENSE);
}

/** Returns the MIT text with the authors of `component` as the copyright holders. */
function mitLicense({ name, authors }: Component, template: string): string {
  const holders =
    authors.map((author) => author.replace(/<.*$/, "").trim()).join(", ") ||
    `The ${name} contributors`;
  return template.trim().replace(/^Copyright.*$/m, () => `Copyright (c) ${holders}`);
}

/**
 * Returns the license texts of `component`. A package without a license file gets the text of its
 * related package or the MIT text. Throws when neither applies.
 */
export async function licenseTexts(
  component: Component,
  components: readonly Component[],
  mitTemplate: string,
): Promise<string[]> {
  const texts = await readLicenseFiles(component.directory);
  if (texts.length > 0) {
    return texts;
  }
  const relatedName = RELATED_PACKAGES.get(component.name);
  const related = components.find(
    ({ name, license }) => name === relatedName && license === component.license,
  );
  if (related) {
    return readLicenseFiles(related.directory);
  }
  if (component.license?.split(/[^\w.-]+/).includes("MIT")) {
    return [mitLicense(component, mitTemplate)];
  }
  const { name, version, license } = component;
  throw new Error(`${name} ${version} (${license}) contains no license text`);
}

/** Returns the notices of all `components` as one text. */
export async function createNotices(
  components: readonly Component[],
  mitTemplate: string,
): Promise<string> {
  const sections = await Promise.all(
    components.map(async (component) => {
      const { name, version, license, repository } = component;
      const header = [
        SEPARATOR,
        `${name} ${version}`,
        `License: ${license ?? "see the license text"}`,
        ...(repository === null ? [] : [`Source: ${repository}`]),
      ];
      const texts = await licenseTexts(component, components, mitTemplate);
      return [header.join("\n"), ...texts].join("\n\n");
    }),
  );
  return `${["Tlack contains the following third-party software.", ...sections].join("\n\n")}\n`;
}

if (import.meta.main) {
  const filters = Bun.argv.slice(2).flatMap((target) => ["--filter-platform", target]);
  if (filters.length === 0) {
    throw new Error("Usage: bun script/third-party-licenses.ts <Rust target>...");
  }
  const metadata = await Bun.$`cargo metadata --format-version 1 --locked ${filters}`
    .cwd(join(ROOT_DIRECTORY, "src-tauri"))
    .json();
  const components = [...linkedCrates(metadata), ...(await npmComponents(ROOT_DIRECTORY))];
  const mitTemplate = await readFile(join(ROOT_DIRECTORY, "LICENSE"), "utf8");
  await Bun.write(Bun.stdout, await createNotices(components, mitTemplate));
}
