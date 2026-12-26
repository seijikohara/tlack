// Every dependency on Slack's URLs and DOM lives in this file. Keep it in sync with
// `src-tauri/src/slack.rs`.

/** Host that serves the Slack web client. The remote capability grants IPC to this host only. */
export const SLACK_CLIENT_HOST = "app.slack.com";

/** Path of the Slack web client on {@link SLACK_CLIENT_HOST}. */
export const SLACK_CLIENT_PATH = "/client";

/** Suffix of the hosts that answer the API requests of the web client. */
const SLACK_HOST_SUFFIX = ".slack.com";

/** Selectors of the Slack top bar, most specific first. */
export const TOP_BAR_SELECTORS: readonly string[] = ['[data-qa="top-nav"]', ".p-ia4_top_nav"];

/** ARIA role of the Slack top bar, used when no selector matches. */
export const TOP_BAR_ROLE = "toolbar";

/** Element that the Slack top bar reserves for native window controls. */
export const TRAFFIC_LIGHT_SPACER_SELECTOR = ".p-ia4_top_nav__native_ui_spacer";

/** Returns whether `url` is an HTTPS page on the Slack client host. */
export function isSlackClientHost(url: URL): boolean {
  return url.protocol === "https:" && url.hostname === SLACK_CLIENT_HOST;
}

/** Returns whether `url` shows the Slack web client, the only page with the Slack top bar. */
export function isSlackClientUrl(url: URL): boolean {
  return (
    isSlackClientHost(url) &&
    (url.pathname === SLACK_CLIENT_PATH || url.pathname.startsWith(`${SLACK_CLIENT_PATH}/`))
  );
}

/** Returns whether a request to `url` goes to a Slack host, such as the host of a workspace. */
export function isSlackRequestUrl(url: URL): boolean {
  return url.protocol === "https:" && url.hostname.endsWith(SLACK_HOST_SUFFIX);
}
