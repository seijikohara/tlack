// Entry point of the initialization script that Rust injects into every main-frame page of the
// main window. It runs before the page's own scripts (see `src-tauri/src/inject.rs`).

import { takeConfig } from "./config.ts";
import { sendNotification } from "./ipc.ts";
import { installNotificationShim } from "./notification.ts";
import { installRequestGate } from "./request-gate.ts";
import { isSlackClientHost, isSlackClientUrl } from "./slack-dom.ts";
import { installTitleBar } from "./title-bar.ts";

/** Global flag that prevents a second initialization in the same document. */
const INSTALLED_FLAG = "__tlackInstalled";

function main(): void {
  const globals = window as unknown as Record<string, unknown>;
  const config = takeConfig(globals);
  if (globals[INSTALLED_FLAG] === true) {
    return;
  }
  Object.defineProperty(window, INSTALLED_FLAG, { value: true });

  const url = new URL(window.location.href);
  // IPC is granted to the Slack client host only; other pages (sign-in, single sign-on) get no
  // integration.
  if (!isSlackClientHost(url)) {
    return;
  }
  installRequestGate(XMLHttpRequest, url.href);
  installNotificationShim(window, sendNotification);
  if (config.integrateTitleBar && isSlackClientUrl(url)) {
    installTitleBar(document, config.trafficLightInset);
  }
}

try {
  main();
} catch (error) {
  // A failure here must not break Slack: log it and leave the page untouched.
  console.error("tlack: initialization failed", error);
}
