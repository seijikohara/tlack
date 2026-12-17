/** Name of the global variable that the Rust prelude defines before the bundle runs. */
export const CONFIG_GLOBAL = "__TLACK_CONFIG__";

/** Operating systems that the Rust side reports. */
export type Platform = "macos" | "windows" | "linux" | "other";

/** Configuration that Rust writes in front of the bundle (see `src-tauri/src/inject.rs`). */
export interface TlackConfig {
  /** Operating system of the running application. */
  readonly platform: Platform;
  /** Whether the window overlays the traffic lights on the Slack top bar (macOS only). */
  readonly integrateTitleBar: boolean;
  /** Width in CSS pixels that the top bar reserves for the traffic lights. */
  readonly trafficLightInset: number;
}

/** Configuration used when the prelude is missing or malformed: every integration is off. */
export const DEFAULT_CONFIG: TlackConfig = Object.freeze({
  platform: "other",
  integrateTitleBar: false,
  trafficLightInset: 0,
});

const PLATFORMS: readonly Platform[] = ["macos", "windows", "linux", "other"];

function isPlatform(value: unknown): value is Platform {
  return typeof value === "string" && (PLATFORMS as readonly string[]).includes(value);
}

/**
 * Reads the configuration from `target[CONFIG_GLOBAL]` and removes the global so that page
 * scripts cannot read it later. Returns {@link DEFAULT_CONFIG} for missing or invalid values.
 */
export function takeConfig(target: Record<string, unknown>): TlackConfig {
  const raw = target[CONFIG_GLOBAL];
  delete target[CONFIG_GLOBAL];
  if (typeof raw !== "object" || raw === null) {
    return DEFAULT_CONFIG;
  }
  const record = raw as Record<string, unknown>;
  const platform = isPlatform(record["platform"]) ? record["platform"] : DEFAULT_CONFIG.platform;
  const integrateTitleBar = record["integrateTitleBar"] === true;
  const inset = record["trafficLightInset"];
  const trafficLightInset =
    typeof inset === "number" && Number.isFinite(inset) && inset >= 0 ? inset : 0;
  return Object.freeze({ platform, integrateTitleBar, trafficLightInset });
}
