# Windows rewrite — frozen reference

Source: main `0153388f36797bbc1decf139845e73f0d85faa22` (Flutter 1.2.15+1).
This working branch leaves the Flutter app, published packages, and server untouched.

## P0 evidence

- 49,488 lines across tracked Dart sources under lib; 112 *_test.dart files.
- ENGINEERING_CONVENTIONS records 610 historical passing tests; this is **not** a fresh run.
- Pinned core: Go 1.24.7 / sing-box 1.13.13-0.20260603083344-78b2e12fbdd8; retain existing go.mod/go.sum and rule-set assets.
- Local machine unavailable at kickoff; installed Windows version, old app cold-start/memory/CPU, and native acceptance remain unmeasured. Record same-host old/new results before declaring P0/P1 complete.

## Parity matrix

| Workflow | Existing source of truth | Milestone / evidence required |
| --- | --- | --- |
| Remote config | lib/config/remote_config.dart, signed_payload_verifier.dart | P1: exact Ed25519 envelope, current/previous key, HTTPS, failed verification rejects, no unsigned fallback |
| Login / session | panel_api.dart, api_client.dart, token_storage.dart | P1: real successful and rejected login, expired session; tokens stay native |
| Native subscription | subscription_parser.dart, sing_box_config.dart | P1: exact native JSON profile/User-Agent; carry only supported node outbounds; no fabricated protocol fields |
| Connection | core_controller.dart, windows_core_process_manager.dart, core/singbox/cli.go | P1: normal-user core; authenticated localhost status; parent PID; mixed port readback and actual traffic |
| System proxy | proxy_setter.dart, wininet_notify.dart | P1: snapshot, only restore owned settings, stale crash recovery, native change broadcast; no proxy toggle without verified core |
| TUN | windows_tun_service_manager.dart, windows_dpapi.dart, windows_tun_conflict_detector.dart, tun_service_windows.go | P1: separate privileged service; DPAPI/native auth, conflict check, start/stop readback, no GUI elevation |
| TUN kill switch | windows_tun_kill_switch.dart, windows/runner/wfp_kill_switch.cpp | P1: preserve dynamic WFP ownership, no unprotected transition; validate cleanup |
| Account, dashboard, nodes, usage | app_controller.dart; v3_dashboard_page, v3_nodes_page, v3_account_page, v3_traffic_page | P2: actual API, subscription status, quota, node metadata, delay and live speeds |
| Shop, orders, payment | v3_shop_page, v3_orders_page and panel_api.dart | P2: existing feature gates, amount/discount, supported payment checkout; isolated commerce tests |
| Invite, wallet, gift card | v3_invite_page, v3_wallet_actions, v3_gift_card_page | P2: existing enabled behavior, feature gates, no production mutations in tests |
| Tickets, notices, registration, password reset | v3_tickets_page, v3_ticket_detail_dialog, v3_auth_view, data_loader.dart | P2: all conditional fields, errors and actual side effects in isolated environment |
| Desktop settings, tray, autostart | v3_settings_page, v3_shell.dart, auto_start.dart, app_identity.dart | P3: 900×700 min, DPI, keyboard, theme, no second running client |
| Packaging / update | litchi_setup.iss, .github/workflows/ci.yml, update_service.dart, update_manifest_verifier.dart | P4: separate preview product, signed manifest, upgrade and rollback; no publish until approved |

Authority: docs/LITCHI_DESIGN_SYSTEM_V1.md. Android, macOS and Linux are deferred, not advertised as supported by this rewrite. Existing app remains available.

## P1 hard acceptance gate

Run Windows app via real UI on a test host. Sign in to isolated test panel, fetch native subscription, choose a node, connect, verify actual proxied HTTP traffic, switch network layer, disconnect, verify original system proxy/TUN/WFP state. Cover incorrect credentials, invalid signed config, unsupported/empty subscription, occupied ports, core unexpected exit, TUN access denied/conflict and recovery. Do not run an active old/new client simultaneously. CI build and fixture test are necessary, not substitutes for same-host verification.

## API authority (2026-12-29)

The current backend's actual contracts, not Flutter's compatibility adapters, govern the rewrite. Reference Rust-Xboard main `2a2535f003141f1c8b24dea3eb7620a9cb7397b2`: `crates/api/src/response.rs`, `routes/passport.rs`, `routes/user.rs`, `routes/guest.rs`, `crates/core/src/services/{passport,user,guest}.rs`, `crates/protocols/src/lib.rs`. The v1 success envelope is status="success", data present; login sends email/password and CAPTCHA fields when required, returns auth_data as Bearer and requires_two_factor as boolean. Challenge exchange uses two_factor_token + code. Guest is_captcha is an integer. getSubscribe returns data.subscribe_url. Subscription download uses native sing-box UA, no panel Authorization header. No fallback to a legacy bare token, unverified config, fake success, or unsigned URL.
If frontend and backend disagree, record source and reproduce before changing either. A genuine backend defect is not preserved for parity and must be handled separately.

## Exact legacy CI baseline (recorded 2026-12-29)

The frozen source commit 0153388 has historical Main Guard run 48280739799:
611 passed, 3 failed (Android traffic light/dark at 390×844: 9.3px overflow; compact at 360×800: 39px overflow), 3 skipped. Native Windows 900×700 visual job 148222313801 passed in run 48280739335. Android remains deferred. These are recorded historical results for the exact commit, not a new same-host benchmark. Do not migrate the mobile overflow or hide failures in the rewrite.
