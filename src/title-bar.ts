import { TOP_BAR_ROLE, TOP_BAR_SELECTORS, TRAFFIC_LIGHT_SPACER_SELECTOR } from "./slack-dom.ts";

/** Attribute that Tauri's built-in `drag.js` reads. */
export const DRAG_REGION_ATTRIBUTE = "data-tauri-drag-region";

/** `drag.js` value that makes every non-interactive descendant start a window drag. */
export const DRAG_REGION_DEEP = "deep";

/** Identifier of the style element that reserves space for the traffic lights. */
export const STYLE_ELEMENT_ID = "tlack-title-bar-style";

/** Smallest height in CSS pixels that the geometry fallback accepts as a top bar. */
export const TOP_BAR_MIN_HEIGHT = 24;

/** Largest height in CSS pixels that the geometry fallback accepts as a top bar. */
export const TOP_BAR_MAX_HEIGHT = 64;

/** Smallest share of the viewport width that the geometry fallback accepts as a top bar. */
export const TOP_BAR_MIN_WIDTH_RATIO = 0.5;

/** The part of `DOMRect` that the geometry check reads. */
export interface Rect {
  readonly top: number;
  readonly height: number;
  readonly width: number;
}

/** Measures an element. Tests replace it because happy-dom does not lay out elements. */
export type RectOf = (element: Element) => Rect;

const measure: RectOf = (element) => element.getBoundingClientRect();

/** Returns whether `rect` looks like a bar along the top edge of the viewport. */
export function isTopBarGeometry(rect: Rect, viewportWidth: number): boolean {
  return (
    rect.top === 0 &&
    rect.height >= TOP_BAR_MIN_HEIGHT &&
    rect.height <= TOP_BAR_MAX_HEIGHT &&
    rect.width >= viewportWidth * TOP_BAR_MIN_WIDTH_RATIO
  );
}

/**
 * Finds the Slack top bar: first by the known selectors, then by any toolbar along the top edge
 * of the viewport. Returns `null` when the page has no top bar.
 */
export function findTopBar(
  document: Document,
  viewportWidth: number,
  rectOf: RectOf = measure,
): HTMLElement | null {
  for (const selector of TOP_BAR_SELECTORS) {
    const element = document.querySelector<HTMLElement>(selector);
    if (element !== null) {
      return element;
    }
  }
  const toolbars = document.querySelectorAll<HTMLElement>(`[role="${TOP_BAR_ROLE}"]`);
  return [...toolbars].find((element) => isTopBarGeometry(rectOf(element), viewportWidth)) ?? null;
}

/**
 * Returns the style sheet that keeps the traffic lights clear of the top bar content.
 * Slack reserves a spacer element for native window controls; when the spacer is missing, the
 * top bar gets left padding instead.
 */
export function buildTitleBarCss(inset: number): string {
  const top = TOP_BAR_SELECTORS[0] ?? "";
  return [
    `${TRAFFIC_LIGHT_SPACER_SELECTOR} { display: block !important; flex: 0 0 auto !important; width: ${inset}px !important; min-width: ${inset}px !important; }`,
    `${top}:not(:has(${TRAFFIC_LIGHT_SPACER_SELECTOR})) { padding-left: ${inset}px !important; }`,
  ].join("\n");
}

/**
 * Reserves space for the traffic lights and marks the Slack top bar as a drag region. A
 * `MutationObserver` marks the top bar again when Slack re-renders it.
 *
 * @returns a function that stops observing and removes the style element created by this call.
 */
export function installTitleBar(
  document: Document,
  inset: number,
  rectOf: RectOf = measure,
): () => void {
  const root = document.documentElement;
  let style: HTMLStyleElement | null = null;
  if (document.getElementById(STYLE_ELEMENT_ID) === null) {
    style = document.createElement("style");
    style.id = STYLE_ELEMENT_ID;
    style.textContent = buildTitleBarCss(inset);
    (document.head ?? root).append(style);
  }

  let marked: HTMLElement | null = null;
  let scheduled = false;
  let disposed = false;
  const apply = (): void => {
    scheduled = false;
    if (disposed) {
      return;
    }
    if (marked?.isConnected === true && marked.hasAttribute(DRAG_REGION_ATTRIBUTE)) {
      return;
    }
    const viewportWidth = document.defaultView?.innerWidth ?? 0;
    marked = findTopBar(document, viewportWidth, rectOf);
    marked?.setAttribute(DRAG_REGION_ATTRIBUTE, DRAG_REGION_DEEP);
  };
  const schedule = (): void => {
    if (!scheduled) {
      scheduled = true;
      queueMicrotask(apply);
    }
  };

  const observer = new MutationObserver(schedule);
  observer.observe(root, { childList: true, subtree: true });
  schedule();

  return () => {
    disposed = true;
    observer.disconnect();
    style?.remove();
  };
}
