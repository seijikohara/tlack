// Prints latest.json, the file that installed copies of Tlack read to find an update.
//
// Usage: bun script/updater-manifest.ts <directory> <version> <base URL>
//
// <directory> contains the packages and their .sig files, and <base URL> is the URL of the
// directory after the upload. Format: https://v2.tauri.app/plugin/updater/#static-json-file
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import configuration from "../src-tauri/tauri.conf.json";
import { toSemver } from "./version.ts";

const SIGNATURE_EXTENSION = ".sig";

/**
 * Updater targets of each package. An installed copy looks for `<os>-<arch>-<installer>` first and
 * for `<os>-<arch>` second.
 */
const TARGETS: readonly (readonly [suffix: string, targets: readonly string[]])[] = [
  [".app.tar.gz", ["darwin-aarch64", "darwin-x86_64"]],
  [".AppImage", ["linux-x86_64"]],
  [".deb", ["linux-x86_64-deb"]],
  [".rpm", ["linux-x86_64-rpm"]],
  ["-setup.exe", ["windows-x86_64"]],
];

/** Bytes 2 to 9 of a minisign key or signature identify the key pair. */
const KEY_ID_START = 2;
const KEY_ID_END = 10;

export interface Manifest {
  version: string;
  pub_date: string;
  platforms: Record<string, { signature: string; url: string }>;
}

export interface ManifestOptions {
  version: string;
  baseUrl: string;
  publicKey: string;
  date: Date;
  /** The content of each .sig file, by the name of the package. */
  signatures: ReadonlyMap<string, string>;
}

/** Returns the identifier of the key pair of a public key or a signature. */
export function keyId(encoded: string): string {
  const [comment, body] = Buffer.from(encoded, "base64").toString().split("\n");
  if (!comment?.startsWith("untrusted comment:") || body === undefined) {
    throw new Error("The value is not a minisign document");
  }
  return Buffer.from(body, "base64").subarray(KEY_ID_START, KEY_ID_END).toString("hex");
}

/** Builds the manifest. Throws when a package is missing or has a signature from another key. */
export function createManifest(options: ManifestOptions): Manifest {
  const expectedKey = keyId(options.publicKey);
  const platforms: Manifest["platforms"] = {};
  for (const [suffix, targets] of TARGETS) {
    const matches = [...options.signatures].filter(([file]) => file.endsWith(suffix));
    const [match] = matches;
    if (match === undefined || matches.length > 1) {
      throw new Error(`Expected one signature for *${suffix}, found ${matches.length}`);
    }
    const [file, signature] = match;
    // Installed copies reject such an update, and the Tauri CLI only warns about it.
    if (keyId(signature) !== expectedKey) {
      throw new Error(`${file}${SIGNATURE_EXTENSION} does not belong to the public key`);
    }
    for (const target of targets) {
      platforms[target] = { signature, url: `${options.baseUrl}/${file}` };
    }
  }
  return {
    // Installed copies reject a manifest whose version has leading zeros.
    version: toSemver(options.version),
    pub_date: options.date.toISOString(),
    platforms,
  };
}

/** Reads the .sig files in `directory`. The keys are the names of the signed packages. */
export async function readSignatures(directory: string): Promise<Map<string, string>> {
  const files = await readdir(directory);
  const signatureFiles = files.filter((file) => file.endsWith(SIGNATURE_EXTENSION)).sort();
  return new Map(
    await Promise.all(
      signatureFiles.map(async (file): Promise<[string, string]> => {
        const text = await readFile(join(directory, file), "utf8");
        return [file.slice(0, -SIGNATURE_EXTENSION.length), text.trim()];
      }),
    ),
  );
}

/** Builds the manifest of the packages in `directory`, which are published under `baseUrl`. */
export async function manifestOfDirectory(
  directory: string,
  version: string,
  baseUrl: string,
): Promise<Manifest> {
  return createManifest({
    version,
    baseUrl,
    publicKey: configuration.plugins.updater.pubkey,
    date: new Date(),
    signatures: await readSignatures(directory),
  });
}

if (import.meta.main) {
  const [directory, version, baseUrl] = Bun.argv.slice(2);
  if (!directory || !version || !baseUrl) {
    throw new Error("Usage: bun script/updater-manifest.ts <directory> <version> <base URL>");
  }
  console.log(JSON.stringify(await manifestOfDirectory(directory, version, baseUrl), null, 2));
}
