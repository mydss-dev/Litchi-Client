# Litchi Windows preview

Independent rewrite branch; Flutter source and releases unchanged. Windows is the only implementation target; Android, macOS and Linux are deferred.

Verified on disposable Windows CI at `357e64c`: retained Go core real proxy traffic, system proxy registry recovery, genuine Wintun/WFP traffic, unsafe install preserving previous service, system→TUN→system transitions with unchanged PID/port, and disconnect protection/cleanup. See [run 52444830852](https://github.com/mydss-dev/Litchi-Client/actions/runs/52444830852). Pinned backend API HTTPS contract fixtures passed. The actual pinned Rust-Xboard/PostgreSQL end-to-end contract job is being added; this is not a production login/installation or full desktop UI acceptance. Do not replace a production installation with this preview.

- Baseline and acceptance: BASELINE.md.
- UI contract: DESIGN.md.
- Actual API: BACKEND_CONTRACT.md.
- Renderer: npm ci && npm run build.
- Native pure tests: cd native && cargo test --locked.
- Real Windows tests: follow the Windows Tauri Preview workflow. The dedicated Rust-Xboard contract job uses disposable PostgreSQL, a test-only local TLS certificate and synthetic data. No production credentials or data are involved.
- Preview executable: build original Windows core using the existing tool/bundle_windows_singbox.ps1 into src-tauri/binaries, set build-time LITCHI_CONFIG_URL and LITCHI_SIGNING_PUBLIC_KEY (optional LITCHI_PREVIOUS_SIGNING_PUBLIC_KEY) to the existing signed-config values, then npm run tauri build -- --no-bundle --ci. Never put the signing private key in the client. No official package or updater is published by preview CI.

Current business increment: authenticated account/plan data, real usage and backend currency, read-only plan catalog; current-user DPAPI session persistence and server-side session revocation are added for acceptance; checkout, CAPTCHA, full visual desktop acceptance and signed installer/upgrade are still pending. Do not imply they work yet.

The commerce increment implements explicit purchase, coupon, top-up, order detail/cancel and checkout with actual backend prices/fees; real DB acceptance is pending. External payment is not executed in QA.
