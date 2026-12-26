import { isSlackRequestUrl } from "./slack-dom.ts";

/**
 * Longest wait for the response to the first request, in milliseconds. After that, the held
 * requests start, so a slow request delays the others but never blocks them.
 */
export const PROBE_TIMEOUT_MS = 3000;

/** Time without a response after which a host counts as cold again, in milliseconds. */
export const IDLE_LIMIT_MS = 10_000;

/** Time source of the gate. Tests replace it. */
export interface Clock {
  /** Returns the time in milliseconds. */
  now(): number;
  after(delay: number, callback: () => void): void;
}

/** Constructor whose requests the gate controls. */
export type RequestConstructor = typeof XMLHttpRequest;

const systemClock: Clock = {
  // `performance.now()` stops in WKWebView while the computer sleeps, but connections still expire.
  now: () => Date.now(),
  after: (delay, callback) => {
    setTimeout(callback, delay);
  },
};

/** Reports the end of the wait for a request, and whether the host answered it. */
type Settle = (answered: boolean) => void;

/** Holds the requests to one host until the host answers the first of them. */
class HostGate {
  readonly #clock: Clock;
  readonly #held: (() => void)[] = [];
  #lastResponse = Number.NEGATIVE_INFINITY;
  #holding = false;

  constructor(clock: Clock) {
    this.#clock = clock;
  }

  /** Runs `start` now, or after the end of the first request to a cold host. */
  pass(start: (settle: Settle) => void): void {
    if (this.#holding) {
      this.#held.push(() => start(this.#record));
    } else if (this.#isWarm()) {
      start(this.#record);
    } else {
      this.#probe(start);
    }
  }

  #isWarm(): boolean {
    const idleTime = this.#clock.now() - this.#lastResponse;
    // The time is negative after the user or the system moved the clock back.
    return idleTime >= 0 && idleTime < IDLE_LIMIT_MS;
  }

  readonly #record: Settle = (answered) => {
    if (answered) {
      this.#lastResponse = this.#clock.now();
    }
  };

  #probe(start: (settle: Settle) => void): void {
    this.#holding = true;
    let waiting = true;
    const settle: Settle = (answered) => {
      this.#record(answered);
      if (waiting) {
        waiting = false;
        this.#release();
      }
    };
    // A timeout counts as an answer. Otherwise a slow host would delay every following request.
    this.#clock.after(PROBE_TIMEOUT_MS, () => {
      if (waiting) {
        settle(true);
      }
    });
    start(settle);
  }

  #release(): void {
    this.#holding = false;
    for (const start of this.#held.splice(0)) {
      try {
        start();
      } catch (error) {
        console.error("tlack: a held request failed to start", error);
      }
    }
  }
}

/** The state of a request between `open` and the native `send`. */
interface OpenedRequest {
  readonly gate: HostGate | undefined;
  /** Calls the native `send`. Defined only while the gate holds the request. */
  held: (() => void) | undefined;
}

function parseUrl(url: string | URL, base: string): URL | undefined {
  try {
    return new URL(url, base);
  } catch {
    // The native `open` reports an invalid URL.
    return undefined;
  }
}

/**
 * Makes `Request` send only one request to a Slack host that has not answered recently, and hold
 * the others until that request ends.
 *
 * After the start and after a pause, Slack sends about ten requests at the same moment over a new
 * HTTP/2 connection. In WKWebView, some of these requests sometimes never get a response, and the
 * page waits for them. Requests that start after the first response do not have this problem. See
 * "Request gate" in `docs/architecture.md`.
 */
export function installRequestGate(
  Request: RequestConstructor,
  pageUrl: string,
  clock: Clock = systemClock,
): void {
  const { prototype } = Request;
  const { open: nativeOpen, send: nativeSend, abort: nativeAbort } = prototype;
  const gates = new Map<string, HostGate>();
  const opened = new WeakMap<XMLHttpRequest, OpenedRequest>();

  function gateFor(requestUrl: string | URL): HostGate | undefined {
    const url = parseUrl(requestUrl, pageUrl);
    if (url === undefined || !isSlackRequestUrl(url)) {
      return undefined;
    }
    const gate = gates.get(url.host) ?? new HostGate(clock);
    gates.set(url.host, gate);
    return gate;
  }

  prototype.open = function (this: XMLHttpRequest, ...args: unknown[]): void {
    const [, url, async] = args as [string, string | URL, boolean?];
    // The browser converts a given third argument to a boolean, so `undefined` means synchronous.
    const isAsync = args.length < 3 || Boolean(async);
    // The caller of a synchronous request waits inside `send`, so the gate cannot hold it.
    opened.set(this, { gate: isAsync ? gateFor(url) : undefined, held: undefined });
    (nativeOpen as (...args: unknown[]) => void).apply(this, args);
  };

  prototype.send = function (this: XMLHttpRequest, body): void {
    const request = opened.get(this);
    if (request?.gate === undefined) {
      nativeSend.call(this, body);
      return;
    }
    const start = () => nativeSend.call(this, body);
    request.held = start;
    request.gate.pass((settle) => {
      // The page aborted the request or opened the instance again while the gate held it.
      if (opened.get(this) !== request) {
        return;
      }
      request.held = undefined;
      this.addEventListener("readystatechange", () => {
        if (this.readyState >= XMLHttpRequest.HEADERS_RECEIVED) {
          // The status is 0 after a network error, a timeout, and `abort`.
          settle(this.status !== 0);
        }
      });
      start();
    });
  };

  prototype.abort = function (this: XMLHttpRequest): void {
    const held = opened.get(this)?.held;
    opened.delete(this);
    // The native `abort` changes the state and fires the events only for a request in progress.
    held?.();
    nativeAbort.call(this);
  };
}
