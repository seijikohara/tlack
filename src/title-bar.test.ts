import { afterEach, describe, expect, test } from "bun:test";
import {
  buildTitleBarCss,
  DRAG_REGION_ATTRIBUTE,
  DRAG_REGION_DEEP,
  findTopBar,
  installTitleBar,
  isTopBarGeometry,
  STYLE_ELEMENT_ID,
} from "./title-bar.ts";

const VIEWPORT_WIDTH = 1200;
const topBarRect = { top: 0, height: 40, width: VIEWPORT_WIDTH };

afterEach(() => {
  document.head.innerHTML = "";
  document.body.innerHTML = "";
});

describe("isTopBarGeometry", () => {
  test.each([
    [{ top: 0, height: 40, width: 1200 }, true],
    [{ top: 0, height: 40, width: 600 }, true],
    [{ top: 0, height: 40, width: 599 }, false],
    [{ top: 8, height: 40, width: 1200 }, false],
    [{ top: 0, height: 12, width: 1200 }, false],
    [{ top: 0, height: 200, width: 1200 }, false],
  ])("%o -> %p", (rect, expected) => {
    expect(isTopBarGeometry(rect, VIEWPORT_WIDTH)).toBe(expected);
  });
});

describe("findTopBar", () => {
  test("finds the top bar by its data-qa attribute", () => {
    document.body.innerHTML = '<div data-qa="top-nav" class="p-ia4_top_nav"></div>';

    const found = findTopBar(document, VIEWPORT_WIDTH, () => topBarRect);

    expect(found?.getAttribute("data-qa")).toBe("top-nav");
  });

  test("falls back to a toolbar with top bar geometry", () => {
    document.body.innerHTML =
      '<div role="toolbar" id="small"></div><div role="toolbar" id="top"></div>';
    const rects = new Map([
      ["small", { top: 300, height: 30, width: 200 }],
      ["top", topBarRect],
    ]);

    const found = findTopBar(
      document,
      VIEWPORT_WIDTH,
      (element) => rects.get(element.id) ?? topBarRect,
    );

    expect(found?.id).toBe("top");
  });

  test("measures with getBoundingClientRect when no measurement is given", () => {
    document.body.innerHTML = '<div role="toolbar" id="top"></div>';
    const toolbar = document.getElementById("top");
    if (toolbar === null) {
      throw new Error("the toolbar is missing");
    }
    toolbar.getBoundingClientRect = () => DOMRect.fromRect({ x: 0, y: 0, ...topBarRect });

    const found = findTopBar(document, VIEWPORT_WIDTH);

    expect(found).toBe(toolbar);
  });

  test("returns null when nothing matches", () => {
    document.body.innerHTML = '<div role="toolbar"></div>';

    const found = findTopBar(document, VIEWPORT_WIDTH, () => ({
      top: 500,
      height: 30,
      width: 100,
    }));

    expect(found).toBeNull();
  });
});

describe("buildTitleBarCss", () => {
  test("reserves the traffic light inset in the native UI spacer", () => {
    const css = buildTitleBarCss(76);

    expect(css).toContain(".p-ia4_top_nav__native_ui_spacer");
    expect(css).toContain("width: 76px !important");
  });

  test("adds left padding to a top bar without the spacer", () => {
    expect(buildTitleBarCss(76)).toContain(":not(:has(.p-ia4_top_nav__native_ui_spacer))");
  });
});

describe("installTitleBar", () => {
  test("injects the style once and marks the top bar as a deep drag region", async () => {
    document.body.innerHTML = '<div data-qa="top-nav"></div>';

    const dispose = installTitleBar(document, 76, () => topBarRect);
    installTitleBar(document, 76, () => topBarRect)();
    await Bun.sleep(0);

    expect(document.querySelectorAll(`#${STYLE_ELEMENT_ID}`)).toHaveLength(1);
    expect(document.querySelector('[data-qa="top-nav"]')?.getAttribute(DRAG_REGION_ATTRIBUTE)).toBe(
      DRAG_REGION_DEEP,
    );
    dispose();
  });

  test("marks a top bar that Slack renders later", async () => {
    const dispose = installTitleBar(document, 76, () => topBarRect);

    const topBar = document.createElement("div");
    topBar.setAttribute("data-qa", "top-nav");
    document.body.append(topBar);
    await Bun.sleep(50);

    expect(topBar.getAttribute(DRAG_REGION_ATTRIBUTE)).toBe(DRAG_REGION_DEEP);
    dispose();
  });

  test("stops observing after dispose", async () => {
    const dispose = installTitleBar(document, 76, () => topBarRect);
    dispose();

    const topBar = document.createElement("div");
    topBar.setAttribute("data-qa", "top-nav");
    document.body.append(topBar);
    await Bun.sleep(50);

    expect(topBar.hasAttribute(DRAG_REGION_ATTRIBUTE)).toBe(false);
  });
});
