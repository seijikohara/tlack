import { describe, expect, test } from "bun:test";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  createOutputs,
  dateInJapan,
  nightlyVersion,
  releaseTags,
  releaseVersion,
  selectVersion,
  toSemver,
} from "./version.ts";

const DATE = "2027.01.05";

describe("dateInJapan", () => {
  test.each([
    ["2027-01-05T14:59:59Z", "2027.01.05"],
    ["2027-01-05T15:00:00Z", "2027.01.06"],
    ["2026-12-31T15:00:00Z", "2027.01.01"],
  ])("changes at midnight in Japan: %s", (instant, date) => {
    expect(dateInJapan(new Date(instant))).toBe(date);
  });
});

describe("releaseTags", () => {
  test("reads only the tags of the date from origin", async () => {
    const directory = await mkdtemp(join(tmpdir(), "tlack-version-"));
    const git = (...parameters: string[]) => Bun.$`git ${parameters}`.cwd(directory).quiet();
    await git("init");
    await git("remote", "add", "origin", ".");
    const object = (await git("hash-object", "-w", "-t", "tree", "/dev/null")).text().trim();
    for (const tag of ["v0.2.0", "v2027.01.04-1", "v2027.01.05-1", "v2027.01.05-2", "nightly"]) {
      await git("update-ref", `refs/tags/${tag}`, object);
    }

    expect(await releaseTags(DATE, directory)).toEqual(["v2027.01.05-1", "v2027.01.05-2"]);
    expect(await releaseTags("2027.01.06", directory)).toEqual([]);
  });
});

describe("releaseVersion", () => {
  test("starts with 1 on each date", () => {
    expect(releaseVersion(DATE, ["v0.2.0", "v2027.01.04-3", "nightly"])).toBe("2027.01.05-1");
  });

  test("follows the highest number of the date", () => {
    const tags = ["v2027.01.05-10", "v2027.01.05-9", "v2027.01.05-1"];

    expect(releaseVersion(DATE, tags)).toBe("2027.01.05-11");
  });

  test("ignores a tag without a number", () => {
    expect(releaseVersion(DATE, ["v2027.01.05-2", "v2027.01.05-beta"])).toBe("2027.01.05-3");
  });
});

describe("nightlyVersion", () => {
  test.each([
    ["on a date without a release", ["v2027.01.04-2"], "2027.01.04-2"],
    ["after a release on the same date", ["v2027.01.04-2", "v2027.01.05-1"], "2027.01.05-1"],
    ["after the last release with the old format", ["v0.2.0"], "0.2.0"],
  ])("is between the last release and the next one %s", (_, tags, last) => {
    const nightly = toSemver(nightlyVersion(DATE, tags, "12"));

    expect(Bun.semver.order(nightly, toSemver(last))).toBe(1);
    expect(Bun.semver.order(nightly, toSemver(releaseVersion(DATE, tags)))).toBe(-1);
    expect(Bun.semver.order(nightly, toSemver(releaseVersion("2027.02.01", tags)))).toBe(-1);
  });

  test("is higher than the previous nightly build", () => {
    const previous = toSemver(nightlyVersion(DATE, [], "9"));

    expect(Bun.semver.order(toSemver(nightlyVersion(DATE, [], "10")), previous)).toBe(1);
  });
});

describe("toSemver", () => {
  test.each([
    ["2027.01.05-1", "2027.1.5-1"],
    ["2027.10.20-10", "2027.10.20-10"],
    ["2027.01.05-0.nightly.7", "2027.1.5-0.nightly.7"],
    ["2027.1.5-1", "2027.1.5-1"],
  ])("removes the leading zeros of %s", (version, expected) => {
    expect(toSemver(version)).toBe(expected);
  });
});

describe("selectVersion", () => {
  test("returns the version of the channel", () => {
    const tags = ["v2027.01.05-1"];

    expect(selectVersion(["release"], DATE, tags)).toBe("2027.01.05-2");
    expect(selectVersion(["nightly", "12"], DATE, tags)).toBe("2027.01.05-1.nightly.12");
  });

  test.each([[[]], [["beta"]], [["nightly"]]])("rejects the arguments %j", (parameters) => {
    expect(() => selectVersion(parameters, DATE, [])).toThrow("Usage: ");
  });
});

describe("createOutputs", () => {
  test("contains both forms of the version", () => {
    expect(createOutputs("2027.01.05-1")).toBe("version=2027.01.05-1\nsemver=2027.1.5-1");
  });
});
