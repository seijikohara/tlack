import { describe, expect, test } from "bun:test";
import { isSlackClientHost, isSlackClientUrl } from "./slack-dom.ts";

describe("isSlackClientHost", () => {
  test.each([
    ["https://app.slack.com/client/T1/C1", true],
    ["https://app.slack.com/", true],
    ["http://app.slack.com/client", false],
    ["https://slack.com/signin", false],
    ["https://acme.slack.com/", false],
    ["https://app.slack.com.evil.example/client", false],
    ["https://evilapp.slack.com/client", false],
  ])("%s -> %p", (url, expected) => {
    expect(isSlackClientHost(new URL(url))).toBe(expected);
  });
});

describe("isSlackClientUrl", () => {
  test.each([
    ["https://app.slack.com/client", true],
    ["https://app.slack.com/client/T1/C1", true],
    ["https://app.slack.com/client/", true],
    ["https://app.slack.com/clientele", false],
    ["https://app.slack.com/t/acme/login", false],
    ["https://slack.com/client", false],
    ["http://app.slack.com/client", false],
  ])("%s -> %p", (url, expected) => {
    expect(isSlackClientUrl(new URL(url))).toBe(expected);
  });
});
