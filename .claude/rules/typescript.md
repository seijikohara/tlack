---
paths:
  - "src/**/*.ts"
  - "package.json"
  - "tsconfig.json"
  - "bunfig.toml"
---

# TypeScript (injected script)

## Constraints of an injected script

- The script runs in the Slack page before Slack's own scripts. Do not add globals other than the ones Rust calls (`__tlackNotificationClick`) and the installation flag.
- A failure must never break Slack. `index.ts` catches every error; features that cannot find what they need do nothing.
- Keep every Slack DOM detail (selectors, roles, URL paths) in `slack-dom.ts`.
- Do not import runtime dependencies other than `@tauri-apps/api`. The bundle size is part of every page load.

## Tooling

- Use Bun only: `bun fmt` for formatting, `bun check` for type checking, `bun test` for tests, `bun build` for bundling, and `bun audit` for dependency audits.
- `tsconfig.json` is strict, including `noUncheckedIndexedAccess` and `exactOptionalPropertyTypes`. Do not weaken it.
- Pin exact dependency versions (`bunfig.toml` sets `install.exact`).
