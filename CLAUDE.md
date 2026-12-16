# Thingi10K Browser — Project Guide

## Project Overview

The app in `viewer/` uses agg-gui and agg-view3d on desktop and WebAssembly.
Both builds embed docs/data/models.json. The Pages workflow builds the browser
module into docs/pkg. See README.md for the build and test commands.

The root package retains the Axum server, dataset API, and offline export tools.
Keep archive reads off the UI thread on desktop and use asynchronous fetch on web.

## Coding Standards

### File length
- **Hard limit: 800 lines.** Files that reach this must be refactored by splitting into
  focused modules before adding more code.
- Never reduce a file's line count by removing comments or blank lines to meet the limit —
  that is not refactoring. Split real logic into separate files/modules.

### Bug workflow — always follow this order
1. **Write a failing test** that reproduces the bug.
2. **Fix the bug.**
3. **Confirm the test passes** (`cargo test`).

Never commit a bug fix that isn't covered by a test.
