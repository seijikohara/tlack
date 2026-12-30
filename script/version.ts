// Prints the version of the next release or of a nightly build as outputs for GitHub Actions:
//
//   version=2027.01.05-1
//   semver=2027.1.5-1
//
// Usage: bun script/version.ts release
//        bun script/version.ts nightly <run number>
//
// docs/release.md describes the format.

/** Japan has no daylight saving time, so its distance to UTC never changes. */
const JAPAN_OFFSET_MS = 9 * 60 * 60 * 1000;

const TAG_REFERENCE = "refs/tags/";

/** Returns the date in Japan as the release tags write it, such as 2027.01.05. */
export function dateInJapan(instant: Date): string {
  const japan = new Date(instant.getTime() + JAPAN_OFFSET_MS);
  return japan.toISOString().slice(0, "YYYY-MM-DD".length).replaceAll("-", ".");
}

/** Reads the names of the release tags of `date` from the remote `origin` of `directory`. */
export async function releaseTags(date: string, directory: string): Promise<string[]> {
  const pattern = `${TAG_REFERENCE}v${date}-*`;
  const output = await Bun.$`git ls-remote --tags origin ${pattern}`.cwd(directory).text();
  return output.split("\n").flatMap((line) => line.split(TAG_REFERENCE).slice(1));
}

/** Returns the number of the last release on `date`, or 0 without a release on that date. */
function lastNumber(date: string, tags: readonly string[]): number {
  const prefix = `v${date}-`;
  const numbers = tags
    .filter((tag) => tag.startsWith(prefix))
    .map((tag) => Number(tag.slice(prefix.length)))
    .filter(Number.isInteger);
  return Math.max(0, ...numbers);
}

/** Returns the version of the next release. */
export function releaseVersion(date: string, tags: readonly string[]): string {
  return `${date}-${lastNumber(date, tags) + 1}`;
}

/**
 * Returns the version of a nightly build. It is higher than the last release and lower than the
 * next one, because the updater offers a release only when its version is higher.
 */
export function nightlyVersion(date: string, tags: readonly string[], run: string): string {
  return `${date}-${lastNumber(date, tags)}.nightly.${run}`;
}

/** Removes the leading zeros of the month and the day, which Semantic Versioning forbids. */
export function toSemver(version: string): string {
  return version.replaceAll(/\.0+(?=\d)/g, ".");
}

/** Returns the version that the arguments of the script select. */
export function selectVersion(
  [channel, run]: readonly string[],
  date: string,
  tags: readonly string[],
): string {
  if (channel === "release") {
    return releaseVersion(date, tags);
  }
  if (channel === "nightly" && run) {
    return nightlyVersion(date, tags, run);
  }
  throw new Error("Usage: bun script/version.ts release | nightly <run number>");
}

/** Returns both forms of `version` as outputs of a workflow step. */
export function createOutputs(version: string): string {
  return `version=${version}\nsemver=${toSemver(version)}`;
}

if (import.meta.main) {
  const date = dateInJapan(new Date());
  const tags = await releaseTags(date, process.cwd());
  console.log(createOutputs(selectVersion(Bun.argv.slice(2), date, tags)));
}
