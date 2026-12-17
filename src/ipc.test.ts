import { afterEach, describe, expect, test } from "bun:test";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { NOTIFY_COMMAND, sendNotification } from "./ipc.ts";

afterEach(() => {
  clearMocks();
});

describe("sendNotification", () => {
  test("invokes the notify command with the request", async () => {
    const calls: { command: string; args: unknown }[] = [];
    mockIPC((command, args) => {
      calls.push({ command, args });
      return null;
    });
    const request = { id: 7, title: "Alice", body: "Hello" };

    await sendNotification(request);

    expect(calls).toEqual([{ command: NOTIFY_COMMAND, args: { request } }]);
  });

  test("rejects when the command is not allowed", async () => {
    mockIPC(() => {
      throw new Error("Command notify not allowed by ACL");
    });

    await expect(sendNotification({ id: 1, title: "A", body: "" })).rejects.toThrow("not allowed");
  });
});
