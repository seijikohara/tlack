import { describe, expect, test } from "bun:test";
import { CONFIG_GLOBAL, DEFAULT_CONFIG, takeConfig } from "./config.ts";

describe("takeConfig", () => {
  test("returns the configuration written by the prelude and removes the global", () => {
    const target: Record<string, unknown> = {
      [CONFIG_GLOBAL]: { platform: "macos", integrateTitleBar: true, trafficLightInset: 76 },
    };

    const config = takeConfig(target);

    expect(config).toEqual({ platform: "macos", integrateTitleBar: true, trafficLightInset: 76 });
    expect(CONFIG_GLOBAL in target).toBe(false);
  });

  test("returns the default configuration when the prelude is missing", () => {
    expect(takeConfig({})).toEqual(DEFAULT_CONFIG);
  });

  test("replaces invalid fields with safe defaults", () => {
    const target: Record<string, unknown> = {
      [CONFIG_GLOBAL]: { platform: "beos", integrateTitleBar: "yes", trafficLightInset: -5 },
    };

    expect(takeConfig(target)).toEqual(DEFAULT_CONFIG);
  });

  test("ignores a non-object prelude", () => {
    expect(takeConfig({ [CONFIG_GLOBAL]: "macos" })).toEqual(DEFAULT_CONFIG);
  });
});
