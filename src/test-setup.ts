// Registers happy-dom globals (window, document, EventTarget) for every test file.
// See https://bun.com/docs/test/dom
import { GlobalRegistrator } from "@happy-dom/global-registrator";

GlobalRegistrator.register({ url: "https://app.slack.com/client/T00000000/C00000000" });
