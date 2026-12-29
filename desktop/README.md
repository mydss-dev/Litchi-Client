# Litchi Windows preview

Independent rewrite workspace. The Flutter source and its releases are unchanged.
Windows only. Android, macOS, and Linux are deferred.
The first increment implements signed XBoard API login and 2FA challenge, native
subscription parsing, and the retained Go core's user-owned lifecycle, with
Windows system-proxy snapshot/restore. CAPTCHA-enabled login, TUN/DPAPI/WFP,
network transition, live account data, full UI and signed installer/upgrade
are not yet accepted. Do not use this preview as a production replacement.

- Baseline and acceptance: BASELINE.md.
- UI contract: DESIGN.md.
- Renderer: npm ci && npm run build.
- Native pure tests: cd native && cargo test --locked.
- Real core test: set LITCHI_TEST_CORE to the absolute built pinned Go core
  executable, then cargo test --locked -- --include-ignored (Windows CI).
- Preview executable: build original Windows core using the existing
  tool/build_singbox_desktop.ps1, copy to src-tauri/binaries/litchi-core.exe,
  set build-time LITCHI_CONFIG_URL and LITCHI_SIGNING_PUBLIC_KEY (optional
  LITCHI_PREVIOUS_SIGNING_PUBLIC_KEY) to the existing signed-config values,
  then npm run tauri build -- --no-bundle --ci. Never put the signing private
  key in the client. No official package or updater is published by preview CI.

The Linux cloud core probe returned "subscribe route updates: operation not
permitted". This is an executor kernel restriction, not a passing real-core
acceptance; no route configuration was weakened to make it pass. Windows
CI must run the unchanged real Go core traffic test before acceptance.

First Windows CI compiled the unchanged core and the Rust native crate; the
real-traffic fixture failed because Windows accepted sockets inherited
nonblocking mode (WSAEWOULDBLOCK). The fixture now explicitly sets accepted
sockets blocking; actual destination, HTTP payload, status and listener
cleanup are still asserted, not skipped. A second run is required.
