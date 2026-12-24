import { invoke } from "@tauri-apps/api/core";

/**
 * Application command that shows a native notification. The remote capability
 * `slack-remote` grants it through the `allow-notify` permission.
 */
export const NOTIFY_COMMAND = "notify";

/**
 * Arguments of {@link NOTIFY_COMMAND}. Mirrors `NotificationRequest` in
 * `src-tauri/src/notification.rs`. The request has no sound option: Slack plays its own
 * notification sound inside the page, and the native notification stays silent.
 */
export interface NotifyRequest {
  /** Identifier that Rust passes back to the page when the user clicks the notification. */
  readonly id: number;
  readonly title: string;
  readonly body: string;
}

/** Sends a notification request to Rust. Rejects when the command is not allowed or fails. */
export function sendNotification(request: NotifyRequest): Promise<void> {
  return invoke<void>(NOTIFY_COMMAND, { request });
}
