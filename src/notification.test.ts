import { describe, expect, mock, test } from "bun:test";
import type { NotifyRequest } from "./ipc.ts";
import {
  createNotificationShim,
  installNotificationShim,
  MAX_TRACKED_NOTIFICATIONS,
  NOTIFICATION_CLICK_FUNCTION,
} from "./notification.ts";

function recordingSender() {
  const requests: NotifyRequest[] = [];
  const send = mock((request: NotifyRequest) => {
    requests.push(request);
    return Promise.resolve();
  });
  return { requests, send };
}

async function flushPromises(): Promise<void> {
  await Promise.resolve();
  await Promise.resolve();
}

describe("createNotificationShim", () => {
  test("reports the granted permission without prompting", async () => {
    const { NotificationClass } = createNotificationShim(recordingSender().send);
    const callback = mock((_permission: NotificationPermission) => undefined);

    const permission = await NotificationClass.requestPermission(callback);

    expect(NotificationClass.permission).toBe("granted");
    expect(permission).toBe("granted");
    expect(callback).toHaveBeenCalledWith("granted");
  });

  test("sends the title and body with a new identifier", () => {
    const { requests, send } = recordingSender();
    const { NotificationClass } = createNotificationShim(send);

    new NotificationClass("Alice", { body: "Hello", silent: true });
    new NotificationClass("Bob");

    expect(requests).toEqual([
      { id: 1, title: "Alice", body: "Hello" },
      { id: 2, title: "Bob", body: "" },
    ]);
  });

  test("exposes the options as read-only properties", () => {
    const { NotificationClass } = createNotificationShim(recordingSender().send);

    const notification = new NotificationClass("Alice", {
      body: "Hello",
      tag: "thread-1",
      icon: "https://example.com/a.png",
      data: { channel: "C1" },
    });

    expect(notification.title).toBe("Alice");
    expect(notification.body).toBe("Hello");
    expect(notification.tag).toBe("thread-1");
    expect(notification.icon).toBe("https://example.com/a.png");
    expect(notification.data).toEqual({ channel: "C1" });
  });

  test("fires show after the native notification is sent", async () => {
    const { NotificationClass } = createNotificationShim(recordingSender().send);
    const notification = new NotificationClass("Alice");
    const onshow = mock(() => undefined);
    notification.onshow = onshow;

    await flushPromises();

    expect(onshow).toHaveBeenCalledTimes(1);
  });

  test("fires error and forgets the notification when sending fails", async () => {
    const shim = createNotificationShim(() => Promise.reject(new Error("denied")));
    const notification = new shim.NotificationClass("Alice");
    const onerror = mock(() => undefined);
    notification.onerror = onerror;

    await flushPromises();

    expect(onerror).toHaveBeenCalledTimes(1);
    expect(shim.dispatchClick(1)).toBe(false);
  });

  test("dispatches a click to the onclick handler and to listeners", () => {
    const shim = createNotificationShim(recordingSender().send);
    const notification = new shim.NotificationClass("Alice");
    const onclick = mock(() => undefined);
    const listener = mock(() => undefined);
    notification.onclick = onclick;
    notification.addEventListener("click", listener);

    const delivered = shim.dispatchClick(1);

    expect(delivered).toBe(true);
    expect(onclick).toHaveBeenCalledTimes(1);
    expect(listener).toHaveBeenCalledTimes(1);
  });

  test("supports listener objects and listener removal", () => {
    const shim = createNotificationShim(recordingSender().send);
    const notification = new shim.NotificationClass("Alice");
    const handleEvent = mock((_event: Event) => undefined);
    const removed = mock(() => undefined);
    notification.addEventListener("click", { handleEvent });
    notification.addEventListener("click", removed);
    notification.removeEventListener("click", removed);

    shim.dispatchClick(1);

    expect(handleEvent).toHaveBeenCalledTimes(1);
    expect(handleEvent.mock.calls[0]?.[0].target).toBe(notification);
    expect(removed).not.toHaveBeenCalled();
  });

  test("ignores clicks for unknown identifiers", () => {
    const shim = createNotificationShim(recordingSender().send);

    expect(shim.dispatchClick(42)).toBe(false);
  });

  test("forgets a notification after close and fires close once", () => {
    const shim = createNotificationShim(recordingSender().send);
    const notification = new shim.NotificationClass("Alice");
    const onclose = mock(() => undefined);
    notification.onclose = onclose;

    notification.close();
    notification.close();

    expect(onclose).toHaveBeenCalledTimes(1);
    expect(shim.dispatchClick(1)).toBe(false);
  });

  test("tracks a bounded number of notifications", () => {
    const shim = createNotificationShim(recordingSender().send);

    for (let index = 0; index <= MAX_TRACKED_NOTIFICATIONS; index += 1) {
      new shim.NotificationClass(`n${index}`);
    }

    expect(shim.dispatchClick(1)).toBe(false);
    expect(shim.dispatchClick(MAX_TRACKED_NOTIFICATIONS + 1)).toBe(true);
  });
});

describe("installNotificationShim", () => {
  test("replaces Notification and exposes the click function to Rust", () => {
    const { requests, send } = recordingSender();
    const target = {} as Window & typeof globalThis;

    installNotificationShim(target, send);
    new target.Notification("Alice");
    const click = (target as unknown as Record<string, unknown>)[NOTIFICATION_CLICK_FUNCTION];

    expect(requests).toHaveLength(1);
    expect(typeof click).toBe("function");
    expect((click as (id: number) => boolean)(1)).toBe(true);
  });

  test("routes service worker notifications through the shim", async () => {
    const { requests, send } = recordingSender();
    class FakeRegistration {}
    const target = { ServiceWorkerRegistration: FakeRegistration } as unknown as Window &
      typeof globalThis;

    installNotificationShim(target, send);
    const registration = new FakeRegistration() as ServiceWorkerRegistration;
    await registration.showNotification("Alice", { body: "Hello" });
    const active = await registration.getNotifications();

    expect(requests).toEqual([{ id: 1, title: "Alice", body: "Hello" }]);
    expect(active).toEqual([]);
  });

  test("reports the notifications permission as granted and delegates other queries", async () => {
    const original = mock((_descriptor: PermissionDescriptor) =>
      Promise.resolve({ state: "denied" } as PermissionStatus),
    );
    const target = {
      navigator: { permissions: { query: original } },
    } as unknown as Window & typeof globalThis;

    installNotificationShim(target, recordingSender().send);
    const notifications = await target.navigator.permissions.query({ name: "notifications" });
    const geolocation = await target.navigator.permissions.query({ name: "geolocation" });

    expect(notifications.state).toBe("granted");
    expect(geolocation.state).toBe("denied");
    expect(original).toHaveBeenCalledTimes(1);
  });
});
