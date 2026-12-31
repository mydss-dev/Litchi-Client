# macOS Tauri preview (first native port)

This branch keeps the tested Rust-Xboard API logic, React interface, Go sing-box core, and the existing authenticated loopback control protocol. It does not change Flutter/main or publish an app.

## Implemented
- macOS SystemConfiguration HTTP/HTTPS proxy, with native authorization and per-service immutable identifier. Read/modify/commit under preferences lock. A private staged recovery record survives abrupt application exit. Only the owned field group is restored; a changed proxy belonging to another application is preserved. PAC/SOCKS conflict fails closed. Existing DNS, bypass lists and unrelated proxy settings are not modified.
- Keychain-backed session storage; no raw session written to disk or shell arguments.
- Bundled native Go binary for matching Intel and Apple Silicon architecture. Parent-process detection stops the orphaned core after the desktop process dies. Temporary plaintext profile files contain node credentials and are created as owner-only.
- Native macOS titlebar, open HTTPS links in default browser, use pasteboard for Telegram bind command, intercept native application quit for system proxy cleanup.
- No TUN, firewall kill switch, login item, or automatic update is advertised as supported before that platform-specific path exists and passes its own test. Windows updater is never reused. The system proxy mode is not full-device protection. Abrupt termination may leave the owned proxy settings until the application is reopened; the next startup validates and restores them. Do not ship before independent user-level authorization and crash recovery checks.

## Build and acceptance
Run on a real macOS machine (not Linux): `bash tool/bundle_tauri_macos_core.sh`, then `cd desktop && npm ci && npm run tauri build -- --ci`. Requires Xcode Command Line Tools and the same Go/Rust versions used on Windows. CI builds and tests both architectures, exercises native Go traffic and a disposable authorized SystemConfiguration lifecycle. No live production account/payment or real operating user's network changes.

Remaining before a normal release: actual non-administrator network permission/cancellation, Keychain consent/relaunch, Wi-Fi/Ethernet service change and sleep/wake, crash-time proxy restoration, two-architecture app launch, trusted signing/notarization, and a real authenticated privileged TUN route/firewall implementation with leak and cleanup tests. Keep the old macOS Flutter build available during these checks.
