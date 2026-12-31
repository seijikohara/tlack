import { describe, expect, test } from "bun:test";
import { mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import configuration from "../src-tauri/tauri.conf.json";
import { createManifest, keyId, manifestOfDirectory, readSignatures } from "./updater-manifest.ts";

const VERSION = "2027.01.05-1";
const BASE_URL = `https://github.com/seijikohara/tlack/releases/download/v${VERSION}`;

/** Encodes a minisign document as Tauri does: base64 of the text with a comment line. */
function minisign(algorithm: string, id: string, length: number): string {
  const body = Buffer.concat([
    Buffer.from(algorithm),
    Buffer.from(id, "hex"),
    Buffer.alloc(length, 1),
  ]);
  return Buffer.from(`untrusted comment: test\n${body.toString("base64")}\n`).toString("base64");
}

const PUBLIC_KEY = minisign("Ed", "0102030405060708", 32);
const SIGNATURE = minisign("ED", "0102030405060708", 64);
const FOREIGN_SIGNATURE = minisign("ED", "ffffffffffffffff", 64);

const PACKAGES = [
  "Tlack-macos-universal.app.tar.gz",
  "Tlack-linux-x64.AppImage",
  "Tlack-linux-x64.deb",
  "Tlack-linux-x64.rpm",
  "Tlack-windows-x64-setup.exe",
];

function signatures(files: readonly string[] = PACKAGES): Map<string, string> {
  return new Map(files.map((file) => [file, SIGNATURE]));
}

const OPTIONS = {
  version: VERSION,
  baseUrl: BASE_URL,
  publicKey: PUBLIC_KEY,
  date: new Date("2027-01-02T03:04:05Z"),
};

describe("keyId", () => {
  test("is equal for a public key and its signature", () => {
    expect(keyId(SIGNATURE)).toBe(keyId(PUBLIC_KEY));
  });

  test("rejects text that is not a minisign document", () => {
    expect(() => keyId("bm90IGEga2V5")).toThrow("not a minisign document");
  });
});

describe("createManifest", () => {
  test("maps every updater target to its package", () => {
    const manifest = createManifest({ ...OPTIONS, signatures: signatures() });

    const urls = Object.fromEntries(
      Object.entries(manifest.platforms).map(([target, { url }]) => [target, url]),
    );
    expect(urls).toEqual({
      "darwin-aarch64": `${BASE_URL}/Tlack-macos-universal.app.tar.gz`,
      "darwin-x86_64": `${BASE_URL}/Tlack-macos-universal.app.tar.gz`,
      "linux-x86_64": `${BASE_URL}/Tlack-linux-x64.AppImage`,
      "linux-x86_64-deb": `${BASE_URL}/Tlack-linux-x64.deb`,
      "linux-x86_64-rpm": `${BASE_URL}/Tlack-linux-x64.rpm`,
      "windows-x86_64": `${BASE_URL}/Tlack-windows-x64-setup.exe`,
    });
  });

  test("contains the version without leading zeros, the date, and the signatures", () => {
    const manifest = createManifest({ ...OPTIONS, signatures: signatures() });

    expect(manifest.version).toBe("2027.1.5-1");
    expect(manifest.pub_date).toBe("2027-01-02T03:04:05.000Z");
    expect(manifest.platforms["darwin-aarch64"]?.signature).toBe(SIGNATURE);
  });

  test("rejects a release without the package of a platform", () => {
    const incomplete = signatures(PACKAGES.filter((file) => !file.endsWith(".deb")));

    expect(() => createManifest({ ...OPTIONS, signatures: incomplete })).toThrow(
      "Expected one signature for *.deb, found 0",
    );
  });

  test("rejects a signature from another key", () => {
    const foreign = signatures().set("Tlack-linux-x64.rpm", FOREIGN_SIGNATURE);

    expect(() => createManifest({ ...OPTIONS, signatures: foreign })).toThrow(
      "Tlack-linux-x64.rpm.sig does not belong to the public key",
    );
  });
});

describe("readSignatures", () => {
  test("reads each .sig file under the name of its package", async () => {
    const directory = await mkdtemp(join(tmpdir(), "tlack-signatures-"));
    await writeFile(join(directory, "Tlack-linux-x64.deb"), "package");
    await writeFile(join(directory, "Tlack-linux-x64.deb.sig"), `${SIGNATURE}\n`);

    expect(await readSignatures(directory)).toEqual(new Map([["Tlack-linux-x64.deb", SIGNATURE]]));
  });
});

describe("manifestOfDirectory", () => {
  test("accepts only signatures of the key in tauri.conf.json", async () => {
    const directory = await mkdtemp(join(tmpdir(), "tlack-release-"));
    const id = keyId(configuration.plugins.updater.pubkey);
    const write = (file: string, content: string) =>
      writeFile(join(directory, `${file}.sig`), content);
    await Promise.all(PACKAGES.map((file) => write(file, minisign("ED", id, 64))));

    const manifest = await manifestOfDirectory(directory, VERSION, BASE_URL);
    await write("Tlack-linux-x64.deb", SIGNATURE);

    expect(manifest.version).toBe("2027.1.5-1");
    await expect(manifestOfDirectory(directory, VERSION, BASE_URL)).rejects.toThrow(
      "Tlack-linux-x64.deb.sig does not belong to the public key",
    );
  });
});
