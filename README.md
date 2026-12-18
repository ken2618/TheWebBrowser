# TheWebBrowser

Phase 1 provides a Rust browser core and a native Linux desktop browser. Each tab renders HTML, CSS and JavaScript using WebKitGTK. The start page and test pages are embedded, so opening them requires no server or internet connection.

## Build and run on Linux

Use a current stable Rust toolchain with Cargo. The development build was tested with Rust 1.92, GTK 4.18 and WebKitGTK 2.52 on Debian 13. The native bindings require GTK 4.8 or later and the WebKitGTK 6.0 API.

On Debian 13 or Ubuntu 24.04, install the native development packages.

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libgtk-4-dev libwebkitgtk-6.0-dev
```

From the project root, run the browser in a graphical desktop session as a regular user.

```sh
cargo run --locked -p thewebbrowser
```

To build and install the executable for your user account, run this command. Cargo normally installs into the bin directory under your Cargo home. The target system also needs the GTK4 and WebKitGTK runtime packages.

```sh
cargo install --locked --path linux
```

With the Cargo bin directory on your PATH, launch the installed browser with zero or more addresses or local files. Each argument opens a tab.

```sh
thewebbrowser browser://fixtures/ fixtures/offline.html
```

## Using the browser

Enter an HTTP or HTTPS URL, a hostname or an absolute file path in the address bar. Bare hosts default to HTTPS, except loopback addresses and localhost, which default to HTTP. The separate start-page search form sends submitted searches to DuckDuckGo. External shortcuts load only when selected.

| Action | Shortcut |
| --- | --- |
| Focus the address bar | Ctrl+L |
| Open or close a tab | Ctrl+T or Ctrl+W |
| Next or previous tab | Ctrl+Tab or Ctrl+Shift+Tab |
| Go back or forward | Alt+Left or Alt+Right |
| Reload | Ctrl+R or F5 |
| Stop loading or restore the address | Escape |
| Return to the start page | Alt+Home |

The spinner and progress bar track WebKit loading. A page can continue running JavaScript and changing layout after those indicators disappear. The session shares in-memory website data across tabs and discards it at exit. Closing the last tab closes the window.

## Local scenarios

Choose **Test pages** on the start page or use the flask button in the toolbar. The same examples can be opened directly from the fixtures directory.

- **Reserved ad space** displays a simulated ad inside an 88-pixel slot. The stripe pattern exposes any space left after removing only the ad.
- **Late content** inserts a banner 1.2 seconds after load and reports the displacement of a button. Replay resets the scenario.
- **Moving target** shifts a button on pointer entry and records which of two harmless buttons received the click.
- **Offline sample** uses a separate image, stylesheet and a script-generated timestamp. Add a sighting, switch tabs, then reload. The count survives tab switching and resets on reload. This provides a baseline for future snapshot tests.

## Verification

For the full Linux run, install the virtual display tools below and run the acceptance command. It includes the native smoke test and runs all eight phases against the current implementation. Pending scenarios remain visible in the report. See the [acceptance guide](acceptance/README.md) for phase requirements, thresholds and the six-platform release check.

```sh
cargo run --locked -p browser-acceptance
```

The portable unit tests require only Rust and Cargo. The full workspace also requires the Linux development packages.

```sh
cargo test --locked -p browser-core
cargo test --locked --workspace
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

The native integration test is opt-in because it creates a GTK window and WebKit processes. Run it on a desktop or use the virtual display command below. It uses built-in pages, local files and temporary loopback listeners. It checks rendering, delayed scripts, movement, navigation, tab state, cancellation, errors and recovery.

```sh
cargo test --locked -p thewebbrowser -- --ignored
```

For a headless Linux session with WebKit sandbox support, install the display and session tools and run the same test under Xvfb.

```sh
sudo apt-get install xvfb xauth dbus-daemon
xvfb-run -a dbus-run-session -- cargo test --locked -p thewebbrowser -- --ignored
```

## Architecture and limits

The portable core owns address parsing, tab identity and selection, navigation commands and per-tab load state. It has no GTK or WebKit dependency. The Linux shell owns window controls and one WebKit view per tab. Its renderer adapter translates commands into WebKit calls and returns events tagged with tab IDs. WebKit maintains actual history entries, including script and redirect navigations.

This is an early development browser. Keep the system WebKitGTK runtime updated and its sandbox enabled. Universal page darkening, ad filtering and space reclamation, rendered-page snapshots, layout locking, the green stability indicator and other platform shells remain future work.

## License

TheWebBrowser is available under the [MIT License](LICENSE). Copyright © 2026 Ken.
