import type { NotifyRequest } from "./ipc.ts";

/**
 * Name of the global function that Rust evaluates when the user clicks a native notification.
 * Keep it in sync with `NOTIFICATION_CLICK_FUNCTION` in `src-tauri/src/notification.rs`.
 */
export const NOTIFICATION_CLICK_FUNCTION = "__tlackNotificationClick";

/** Number of notifications kept for click dispatch. Older notifications are forgotten first. */
export const MAX_TRACKED_NOTIFICATIONS = 100;

const GRANTED: NotificationPermission = "granted";

/** Sends a notification request to the native side. */
export type NotificationSender = (request: NotifyRequest) => Promise<void>;

type NotificationEventType = "click" | "close" | "error" | "show";
type NotificationHandler = ((this: Notification, event: Event) => unknown) | null;

/** Constructor that replaces `window.Notification`. */
export type NotificationConstructor = typeof Notification;

/** A `Notification` replacement and the click dispatcher that Rust calls. */
export interface NotificationShim {
  readonly NotificationClass: NotificationConstructor;
  /** Fires `click` on the notification with `id`. Returns whether the notification was found. */
  dispatchClick(id: number): boolean;
}

/**
 * Creates a `Notification` replacement that forwards notifications to `send`.
 *
 * WKWebView does not back the web Notification API, so Slack would otherwise never notify.
 * The replacement reports the permission as granted because desktop notifications need no
 * permission prompt in Tauri.
 */
export function createNotificationShim(send: NotificationSender): NotificationShim {
  const tracked = new Map<number, ShimNotification>();
  let nextId = 1;

  function fire(notification: ShimNotification, type: NotificationEventType): void {
    const event = new Event(type);
    Object.defineProperties(event, {
      target: { value: notification },
      currentTarget: { value: notification },
    });
    const handler = notification[`on${type}`];
    if (typeof handler === "function") {
      handler.call(notification as unknown as Notification, event);
    }
    notification.dispatchEvent(event);
  }

  function track(id: number, notification: ShimNotification): void {
    tracked.set(id, notification);
    if (tracked.size > MAX_TRACKED_NOTIFICATIONS) {
      const oldest = tracked.keys().next();
      if (oldest.done !== true) {
        tracked.delete(oldest.value);
      }
    }
  }

  // The class keeps its own listener registry instead of extending EventTarget: an EventTarget
  // subclass calls `on<type>` handlers in some DOM implementations (happy-dom) and not in others
  // (WebKit), so `fire` calls the handler property explicitly and the registry calls listeners.
  class ShimNotification {
    static get permission(): NotificationPermission {
      return GRANTED;
    }

    static readonly maxActions = 0;

    static requestPermission(
      callback?: NotificationPermissionCallback,
    ): Promise<NotificationPermission> {
      callback?.(GRANTED);
      return Promise.resolve(GRANTED);
    }

    readonly title: string;
    readonly body: string;
    readonly tag: string;
    readonly icon: string;
    readonly badge: string;
    readonly data: unknown;
    readonly dir: NotificationDirection;
    readonly lang: string;
    readonly silent: boolean | null;
    readonly requireInteraction: boolean;

    onclick: NotificationHandler = null;
    onclose: NotificationHandler = null;
    onerror: NotificationHandler = null;
    onshow: NotificationHandler = null;

    readonly #id: number;
    readonly #listeners = new Map<string, Set<EventListenerOrEventListenerObject>>();
    #closed = false;

    constructor(title: string, options: NotificationOptions = {}) {
      this.title = String(title);
      this.body = options.body ?? "";
      this.tag = options.tag ?? "";
      this.icon = options.icon ?? "";
      this.badge = options.badge ?? "";
      this.data = options.data ?? null;
      this.dir = options.dir ?? "auto";
      this.lang = options.lang ?? "";
      this.silent = options.silent ?? null;
      this.requireInteraction = options.requireInteraction ?? false;
      this.#id = nextId;
      nextId += 1;
      track(this.#id, this);

      const id = this.#id;
      send({ id, title: this.title, body: this.body }).then(
        () => fire(this, "show"),
        () => {
          tracked.delete(id);
          fire(this, "error");
        },
      );
    }

    close(): void {
      if (this.#closed) {
        return;
      }
      this.#closed = true;
      tracked.delete(this.#id);
      fire(this, "close");
    }

    addEventListener(type: string, listener: EventListenerOrEventListenerObject | null): void {
      if (listener === null) {
        return;
      }
      const listeners = this.#listeners.get(type) ?? new Set();
      listeners.add(listener);
      this.#listeners.set(type, listeners);
    }

    removeEventListener(type: string, listener: EventListenerOrEventListenerObject | null): void {
      if (listener !== null) {
        this.#listeners.get(type)?.delete(listener);
      }
    }

    dispatchEvent(event: Event): boolean {
      for (const listener of [...(this.#listeners.get(event.type) ?? [])]) {
        if (typeof listener === "function") {
          listener.call(this, event);
        } else {
          listener.handleEvent(event);
        }
      }
      return !event.defaultPrevented;
    }
  }

  return {
    NotificationClass: ShimNotification as unknown as NotificationConstructor,
    dispatchClick(id: number): boolean {
      const notification = tracked.get(id);
      if (notification === undefined) {
        return false;
      }
      fire(notification, "click");
      return true;
    },
  };
}

function grantedPermissionStatus(): PermissionStatus {
  const status = new EventTarget() as PermissionStatus;
  Object.defineProperties(status, {
    name: { value: "notifications" },
    state: { value: GRANTED },
    onchange: { value: null, writable: true },
  });
  return status;
}

/**
 * Replaces the page's notification APIs with the shim and exposes the click dispatcher to Rust.
 *
 * - `window.Notification`
 * - `ServiceWorkerRegistration.prototype.showNotification` and `getNotifications`
 * - `navigator.permissions.query({ name: "notifications" })`
 */
export function installNotificationShim(
  target: Window & typeof globalThis,
  send: NotificationSender,
): NotificationShim {
  const shim = createNotificationShim(send);
  Object.defineProperty(target, "Notification", {
    value: shim.NotificationClass,
    writable: true,
    configurable: true,
  });
  Object.defineProperty(target, NOTIFICATION_CLICK_FUNCTION, {
    value: (id: number) => shim.dispatchClick(id),
  });

  const registration = (target as { ServiceWorkerRegistration?: typeof ServiceWorkerRegistration })
    .ServiceWorkerRegistration;
  if (registration !== undefined) {
    Object.defineProperties(registration.prototype, {
      showNotification: {
        value(title: string, options?: NotificationOptions): Promise<void> {
          new shim.NotificationClass(title, options);
          return Promise.resolve();
        },
        writable: true,
        configurable: true,
      },
      getNotifications: {
        value(): Promise<Notification[]> {
          return Promise.resolve([]);
        },
        writable: true,
        configurable: true,
      },
    });
  }

  const permissions = (target as { navigator?: Navigator }).navigator?.permissions;
  if (permissions !== undefined) {
    const query = permissions.query.bind(permissions);
    Object.defineProperty(permissions, "query", {
      value(descriptor: PermissionDescriptor): Promise<PermissionStatus> {
        return descriptor.name === "notifications"
          ? Promise.resolve(grantedPermissionStatus())
          : query(descriptor);
      },
      writable: true,
      configurable: true,
    });
  }

  return shim;
}
