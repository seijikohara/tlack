import { beforeEach, describe, expect, spyOn, test } from "bun:test";
import {
  type Clock,
  IDLE_LIMIT_MS,
  installRequestGate,
  PROBE_TIMEOUT_MS,
  type RequestConstructor,
} from "./request-gate.ts";

const API = "https://acme.slack.com/api/client.boot";
const EDGE_API = "https://edgeapi.slack.com/cache/T1/users/list";
const OTHER_SITE = "https://example.com/data";

/** A clock that moves only when a test advances it. */
class ManualClock implements Clock {
  #now = 0;
  #timers: { at: number; callback: () => void }[] = [];

  now(): number {
    return this.#now;
  }

  after(delay: number, callback: () => void): void {
    this.#timers.push({ at: this.#now + delay, callback });
  }

  advance(duration: number): void {
    this.#now += duration;
    const due = this.#timers.filter(({ at }) => at <= this.#now);
    this.#timers = this.#timers.filter(({ at }) => at > this.#now);
    for (const { callback } of due) {
      callback();
    }
  }
}

/** Bodies that reached the network, in the order of the native `send` calls. */
let sent: unknown[];
let clock: ManualClock;
let Request: ReturnType<typeof createRequestClass>;

/** Creates a class with the parts of `XMLHttpRequest` that the gate uses, without a network. */
function createRequestClass() {
  return class FakeRequest extends EventTarget {
    readyState = 0;
    status = 0;
    #sending = false;

    open(_method: string, _url: string | URL, _async?: boolean): void {
      this.#move(1);
    }

    send(body?: unknown): void {
      if (body === "broken") {
        throw new Error("send failed");
      }
      this.#sending = true;
      sent.push(body);
    }

    /** Fires the events that the XMLHttpRequest standard defines for a request in progress. */
    abort(): void {
      if (this.#sending) {
        this.#sending = false;
        this.#move(4);
        this.dispatchEvent(new Event("abort"));
        this.dispatchEvent(new Event("loadend"));
      }
      this.readyState = 0;
    }

    /** Simulates the arrival of the response headers. */
    respond(): void {
      this.status = 200;
      this.#move(2);
    }

    /** Simulates a network error. */
    fail(): void {
      this.#move(4);
    }

    #move(readyState: number): void {
      this.readyState = readyState;
      this.dispatchEvent(new Event("readystatechange"));
    }
  };
}

function request(url: string, body: string): InstanceType<typeof Request> {
  const instance = new Request();
  instance.open("POST", url);
  instance.send(body);
  return instance;
}

beforeEach(() => {
  sent = [];
  clock = new ManualClock();
  Request = createRequestClass();
  installRequestGate(Request as unknown as RequestConstructor, "https://app.slack.com/", clock);
});

describe("installRequestGate", () => {
  test("holds the requests to a cold host until the first response", () => {
    const probe = request(API, "probe");
    request(API, "second");
    request(API, "third");
    expect(sent).toEqual(["probe"]);

    probe.respond();

    expect(sent).toEqual(["probe", "second", "third"]);
  });

  test("sends at once while the host responds", () => {
    request(API, "probe").respond();
    clock.advance(IDLE_LIMIT_MS - 1);

    request(API, "second");
    request(API, "third");

    expect(sent).toEqual(["probe", "second", "third"]);
  });

  test("holds the requests again after the host was idle", () => {
    request(API, "probe").respond();
    clock.advance(IDLE_LIMIT_MS);

    request(API, "new probe");
    request(API, "second");

    expect(sent).toEqual(["probe", "new probe"]);
  });

  test("counts the responses to held requests as activity", () => {
    const probe = request(API, "probe");
    const held = request(API, "held");
    probe.respond();
    clock.advance(IDLE_LIMIT_MS - 1);
    held.respond();
    clock.advance(IDLE_LIMIT_MS - 1);

    request(API, "third");
    request(API, "fourth");

    expect(sent).toEqual(["probe", "held", "third", "fourth"]);
  });

  test("releases the held requests when the first request fails", () => {
    const probe = request(API, "probe");
    request(API, "second");

    probe.fail();

    expect(sent).toEqual(["probe", "second"]);
  });

  test("does not count a failed request as a response", () => {
    request(API, "probe").fail();

    request(API, "new probe");
    request(API, "second");

    expect(sent).toEqual(["probe", "new probe"]);
  });

  test("keeps holding when an older request ends", () => {
    const old = request(API, "old");
    old.respond();
    clock.advance(IDLE_LIMIT_MS);
    request(API, "probe");
    request(API, "second");

    old.respond();

    expect(sent).toEqual(["old", "probe"]);
  });

  test("releases the held requests when no response arrives in time", () => {
    request(API, "probe");
    request(API, "second");
    clock.advance(PROBE_TIMEOUT_MS - 1);
    expect(sent).toEqual(["probe"]);

    clock.advance(1);

    expect(sent).toEqual(["probe", "second"]);
  });

  test("ignores the timeout of an earlier first request", () => {
    request(API, "probe").respond();
    clock.advance(IDLE_LIMIT_MS);
    request(API, "new probe");
    request(API, "second");

    clock.advance(PROBE_TIMEOUT_MS - 1);

    expect(sent).toEqual(["probe", "new probe"]);
  });

  test("treats each host separately", () => {
    request(API, "api");
    request(EDGE_API, "edge");

    expect(sent).toEqual(["api", "edge"]);
  });

  test("resolves relative URLs against the page", () => {
    request("/api/one", "probe");
    request("https://app.slack.com/api/two", "second");

    expect(sent).toEqual(["probe"]);
  });

  test("does not hold requests to other sites", () => {
    request(OTHER_SITE, "first");
    request(OTHER_SITE, "second");

    expect(sent).toEqual(["first", "second"]);
  });

  // The third argument is a boolean in the standard, so every falsy value means synchronous.
  test.each([false, undefined, null, 0])(
    "does not hold a synchronous request, because its caller waits for the response (%p)",
    (async) => {
      request(API, "probe");

      const synchronous = new Request();
      synchronous.open("POST", API, async as boolean);
      synchronous.send("synchronous");

      expect(sent).toEqual(["probe", "synchronous"]);
    },
  );

  test("leaves an invalid URL to the native error", () => {
    expect(() => request("https://", "invalid")).not.toThrow();
    expect(sent).toEqual(["invalid"]);
  });

  test("sends the other held requests when one of them throws", () => {
    const logError = spyOn(console, "error").mockImplementation(() => {});
    const probe = request(API, "probe");
    request(API, "broken");
    request(API, "third");

    probe.respond();

    expect(sent).toEqual(["probe", "third"]);
    expect(logError).toHaveBeenCalledTimes(1);
    logError.mockRestore();
  });

  test("aborts a held request with the native events and does not send it later", () => {
    const probe = request(API, "probe");
    const events: string[] = [];
    const held = request(API, "held");
    for (const type of ["readystatechange", "abort", "loadend"]) {
      held.addEventListener(type, () => events.push(`${type} ${held.readyState}`));
    }

    held.abort();
    const sentByAbort = [...sent];
    probe.respond();

    expect(events).toEqual(["readystatechange 4", "abort 4", "loadend 4"]);
    expect(held.readyState).toBe(0);
    expect(sent).toEqual(sentByAbort);
  });

  test("aborts a request in progress only once", () => {
    const probe = request(API, "probe");

    probe.abort();

    expect(sent).toEqual(["probe"]);
    expect(probe.readyState).toBe(0);
  });

  test("holds the requests when the system clock moved back", () => {
    request(API, "probe").respond();
    clock.advance(-1);

    request(API, "new probe");
    request(API, "second");

    expect(sent).toEqual(["probe", "new probe"]);
  });

  test("does not send the old request of an instance that the page opened again", () => {
    const probe = request(API, "probe");
    const reused = request(API, "old");
    reused.open("POST", API);
    reused.send("new");

    probe.respond();

    expect(sent).toEqual(["probe", "new"]);
  });

  test("measures the time with the system clock by default", () => {
    const SystemRequest = createRequestClass();
    installRequestGate(SystemRequest as unknown as RequestConstructor, "https://app.slack.com/");
    Request = SystemRequest;

    const probe = request(API, "probe");
    request(API, "second");
    probe.respond();
    request(API, "third");

    expect(sent).toEqual(["probe", "second", "third"]);
  });

  test("counts the time that the computer sleeps", () => {
    const SystemRequest = createRequestClass();
    installRequestGate(SystemRequest as unknown as RequestConstructor, "https://app.slack.com/");
    Request = SystemRequest;
    request(API, "probe").respond();
    const wakeTime = Date.now() + IDLE_LIMIT_MS;
    const dateNow = spyOn(Date, "now").mockReturnValue(wakeTime);

    request(API, "new probe");
    request(API, "second");
    dateNow.mockRestore();

    expect(sent).toEqual(["probe", "new probe"]);
  });
});
