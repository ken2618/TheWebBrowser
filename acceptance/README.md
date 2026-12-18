# Browser acceptance

Run from the checkout root with stable Rust, Git, the Linux development packages, Xvfb, xauth and dbus-run-session. The runner starts a private 24-bit display, uses local HTTP fixtures and creates a temporary profile for each scenario. No public website is required. Keep WebKit's sandbox enabled. Run on a Linux host that supports it.

The hosted Ubuntu CI runner denies the user namespace mapping required by WebKit. Its isolated test step disables the WebKit process sandbox only for the local fixture run. The runner checks out without persisted credentials. This exercise does not establish that the sandbox works. The application and local runner do not disable it.

## Commands

| Command | Required result |
| --- | --- |
| `cargo test --locked -p browser-core -p browser-acceptance` | Portable unit, integration, server and reporting checks pass. No GUI is launched. |
| `cargo run --locked -p browser-acceptance` | Run the prerequisite tests, native smoke test and every scenario. Current regressions and harness errors fail the run. Known future assertions report pending. |
| `cargo run --locked -p browser-acceptance -- --through 4` | Also require all scenarios through Phase 4, including darkening, ad removal and offline reopening. Use any phase from 1 to 8. |
| `cargo run --locked -p browser-acceptance -- --through 8` | Every Linux scenario must pass. Other platforms can still be incomplete. |
| `cargo run --locked -p browser-acceptance -- --strict` | Rerun Linux with all expectations required and verify results for all six platforms. |
| `cargo run --locked -p browser-acceptance -- --verify` | Verify existing reports without launching browsers. Returns nonzero for missing or incomplete coverage. |

A successful default run can still say **Full acceptance INCOMPLETE**. Each platform writes a JSON report to `target/acceptance/<platform>.json`. The release check requires the same Git revision, passed prerequisites, the exact scenario inventory and one passing result per scenario on every platform. Missing, duplicated, skipped, pending, malformed, stale or failed results block completion. Run release checks on clean checkouts of the same commit. Reports are test evidence from trusted runners.

Each scenario runs even if its feature is still in development. A known unmet expectation is pending only above the required phase. Failures during setup, a driver crash, an invalid reply or a timeout waiting for the driver are errors at every phase. A future expectation that already works is recorded as a pass. When a phase ships, raise the default required phase or make its cases mandatory in the inventory. Retain the original assertions. CI also accepts a phase number for manual runs.

## What the scenarios measure

| Phase | Observable behaviour |
| --- | --- |
| 1 | Redirected addresses and history, stop and retry, background completion, interrupted connections and invalid input. The Linux smoke test covers built-in pages and local files. |
| 2 | Actual screen pixels for the page, delayed panel and frame, readable text, white flashes, unchanged image and video poster colours and an existing dark region. |
| 3 | Server request counts, script side effects, ad-slot geometry, two insertions of a simulated ad and continued visibility of legitimate editorial content. |
| 4 | A fresh random marker identifies JavaScript re-execution. Compare it together with text, stylesheet geometry and image dimensions after leaving and reopening the URL. Require no network requests. Repeat offline, with a clean process using the same profile and with distinct queries. Test no-store privacy and mandatory revalidation separately. |
| 5 | Compare target positions during hover, press, late insertion and font substitution. Send real pointer events at the original coordinates. Exactly one trusted click must reach the intended button, including when another element tries to cover it. Normal expansion must still work. |
| 6 | Inspect the browser controls for a visible green signal. Hold a script response, run harmless timers, replace controls, interrupt navigation and switch tabs. Require readiness, withdrawal and recovery. |
| 7 | Terminate a test renderer and reload. Check shell memory across tab churn, local navigation latency and origin isolation. |
| 8 | Run the same inventory against each wrapper, including start, tab selection, closing, CSS, scripts, images and home navigation. |

The unprotected ad gap and moving-button checks run separately in a plain WebKit view to validate the original fixtures. Those behaviours are undesirable in the protected browser. New local scenarios are served by the runner and never shipped in the application.

## Initial measurement assumptions

These are explicit test budgets for controlled fixtures. Revisit them with measurements on target hardware.

- The virtual display uses scale 1. Dark surfaces have relative luminance below 0.18 and light text needs at least 4.5 to 1 contrast. The flash check samples a background point during the first 900 ms and flags luminance of 0.85 or higher. Sampling can miss shorter flashes. The media check covers a still image and a video poster, not video decoding.
- A restored page must match its generated state within 1.5 seconds with no new HTTP requests during observation. Requests to a disconnected fixture origin are counted and closed without a response. The browser should respect no-store and must-revalidate directives.
- Stable controls retain their rounded CSS-pixel centres. The readiness check allows three seconds for a stable page and 900 ms to withdraw the signal during repeated changes. Linux currently detects at least 12 strongly green pixels above the page. Replace this heuristic with the actual indicator bounds when the control exists.
- Six local navigations should finish in ten seconds. After twelve tab cycles, shell resident memory growth must stay below 96 MiB. This excludes separate renderer processes. These checks provide regression thresholds, not an exhaustive resource or security audit.

## Additional wrappers

Linux has a test-only adapter. macOS, Windows, FreeBSD, iOS and Android need native adapters and a host capable of running each wrapper. Portable tests on a host never count as a native browser report.

Run `cargo run --locked -p browser-acceptance -- --adapter macos /absolute/driver --through 8` with the corresponding platform name and executable. Collect each platform report into the same report directory before verification. For mobile, the host driver must forward the temporary loopback origins to the device or simulator and translate coordinates.

The driver runs the real shell and uses a fresh profile directory supplied by TWB_PROFILE. A restart reuses that directory. It reads one JSON object per line on standard input and emits one line prefixed with TWB: followed by a JSON value. The first reply has a ready field containing the platform name. Each subsequent request has an op field. Mutating actions return null unless specified. Fail unsupported commands explicitly.

| Operation | Fields and response |
| --- | --- |
| open | Submit url through the address bar. |
| action | Invoke name, one of new, close, next, previous, back, forward, reload, refresh, home or stop. Refresh uses the current reload or cancel button. |
| state | Return title, uri, address, tabs, load, notice, back, forward and busy. Load values are idle, loading, finished, failed and stopped. |
| js | Evaluate code as a page expression and return its JSON value. |
| pixels | Return row-major RGB triples for x, y, width and height in viewport coordinates. The default dimensions are one pixel. |
| pointer | Send a native move, down or up from mouse at viewport x and y. |
| green | Return the visible state of the readiness light as a boolean. |
| memory | Return shell resident memory in KiB. |
| crash | Terminate the current test renderer through the platform's supported test API. |
| quit | Close and exit successfully without another reply. |
