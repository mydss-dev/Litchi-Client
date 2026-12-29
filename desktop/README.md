# Litchi Windows preview

Independent rewrite branch; Flutter source and releases unchanged. Windows is the only implementation target; Android, macOS and Linux are deferred.

Verified on disposable Windows CI at `357e64c`: retained Go core real proxy traffic, system proxy registry recovery, genuine Wintun/WFP traffic, unsafe install preserving previous service, system→TUN→system transitions with unchanged PID/port, and disconnect protection/cleanup. See [run 52444830852](https://github.com/mydss-dev/Litchi-Client/actions/runs/52444830852). Actual pinned Rust-Xboard/PostgreSQL HTTPS contract passed for login, query, subscription, session restoration/revocation and commerce at 70fecb6 (run 52451618450); this is not a production login/installation or full desktop UI acceptance. Do not replace a production installation with this preview.

- Baseline and acceptance: BASELINE.md.
- UI contract: DESIGN.md.
- Actual API: BACKEND_CONTRACT.md.
- Renderer: npm ci && npm run build.
- Native pure tests: cd native && cargo test --locked.
- Real Windows tests: follow the Windows Tauri Preview workflow. The dedicated Rust-Xboard contract job uses disposable PostgreSQL, a test-only local TLS certificate and synthetic data. No production credentials or data are involved.
- Preview executable: build original Windows core using the existing tool/bundle_windows_singbox.ps1 into src-tauri/binaries, set build-time LITCHI_CONFIG_URL and LITCHI_SIGNING_PUBLIC_KEY (optional LITCHI_PREVIOUS_SIGNING_PUBLIC_KEY) to the existing signed-config values, then npm run tauri build -- --no-bundle --ci. Never put the signing private key in the client. No official package or updater is published by preview CI.

Verified business increments: account/plan data, real usage/currency, catalog, DPAPI persistence, current-session revocation, coupon, subscription order, cancellation/refund, balance checkout, top-up/order status, and EPay redirect generation in disposable DB. Actual gateway payment is never executed in QA. Full interactive CAPTCHA, desktop visual/device acceptance, signed installer and upgrade remain pending.

Native register and password reset now use the same selected signed API endpoint, exact conditional email/invite fields, one-time email codes, and actual backend success flags. CAPTCHA-enabled registration/recovery can be handled on the configured official website; the desktop preview still cannot complete interactive Turnstile/reCAPTCHA (requires a provider-authorized desktop origin or a reviewed browser-to-app flow). It fails closed, never reuses or bypasses a challenge. New acceptance job runs a loopback-only synthetic SMTP sink in its explicitly allowed development mode and checks native registration, real email delivery, password reset and missing CAPTCHA refusal; registration, SMTP delivery, invite consumption, password reset and actual CAPTCHA missing-token denial passed at cc24d04 (run 52453969406). No external email or production configuration is changed.

Support, announcements and knowledge base contract passed at 61ae2e8 (run 52456915511); Windows and actual device acceptance are tracked separately.

Gift card check/redeem, invitation code/link, real commission details, transfer and withdrawal ticket passed the actual pinned backend test at 23af195 (run 52457583452).

Account security/traffic implemented: reminder preferences, change password, active sessions and revoke other session, disconnect and rotate subscription credentials then refresh actual nodes, current-month charged traffic records. Actual backend acceptance passed at 8aa71e9 (run 52459428736); Windows regression tracked separately.

Node search, protocol filter, live selector/auto choice, and actual per-outbound HTTPS response latency are connected. Exact Windows real core acceptance pending; Linux sandbox has no route monitor permission.

P4 installation acceptance now builds a dedicated per-machine NSIS QA package with localhost-only configuration (not a distributable production installer). The actual installer is exercised for Program Files resources, installed GUI initialization and normal exit, SCM service ownership and uninstall, and owned versus foreign startup entries. The TUN job uses that same installed package, not a manually staged Program Files directory. The installer refuses to force-close an active app, preserving the normal proxy/TUN cleanup path. Actual user-account UAC consent, real signed preview updates and final production-configured installer remain separate gates.

The Windows preview update source is deliberately independent from Flutter. A future configured preview build uses explicit `LITCHI_PREVIEW_UPDATE_URL` plus existing Ed25519 public keys and a signed payload with `channel: "windows-tauri-preview"`, `update_version`, `update_download_url`, `update_sha256` and optional `update_changelog`. It honors signed panel `update_enabled`, and automatic checking never starts an installer. No configured channel is shipped by QA. Native actual HTTPS tests verify signature, exact preview identity, version, streamed SHA-256, failure cleanup and tampering rejection; installer launch remains explicit, must restore owned network state, and requires Windows elevation. Publishing a signed preview update manifest and real signed installer is still a separate release decision.
