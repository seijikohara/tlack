import { describe, expect, test } from "bun:test";
import { isSlackClientHost, isSlackClientUrl, isSlackRequestUrl } from "./slack-dom.ts";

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

describe("isSlackRequestUrl", () => {
  test.each([
    ["https://acme.slack.com/api/client.boot", true],
    ["https://edgeapi.slack.com/cache/T1/users/list", true],
    ["https://acme.enterprise.slack.com/api/client.boot", true],
    ["https://app.slack.com/client", true],
    ["http://acme.slack.com/api/client.boot", false],
    ["https://slack.com.evil.example/api", false],
    ["https://evilslack.com/api", false],
    ["https://example.com/", false],
  ])("%s -> %p", (url, expected) => {
    expect(isSlackRequestUrl(new URL(url))).toBe(expected);
  });
});
