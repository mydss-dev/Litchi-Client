# Windows batch audit — 2026-12-30

Baseline remote 245d4e462931cd62acceca1c632d302272f188ba, local 0a7ce66. Five CI jobs passed; production renderer build unchanged. 
User asked not to rebuild a package for every issue. Group findings, fix and verify together. No production writes or OS proxy changes.

## Reproduced through actual rendered application (synthetic IPC only)

| ID | Observed | Intended behavior | Evidence |
|---|---|---|---|
| B1 | Copying second invite link changes first-code preview, subsequent main copy copies second. | Keep primary displayed link tied to its shown first code, copying individual code should not mutate it. | INVITE_SECOND_OVERRIDES_PRIMARY both QA-TWO. |
| B2 | Gift flag true / shop flag false hides every gift redemption entry. | If independently enabled, expose a reachable entry and return to a valid page. Confirm backend flag semantics. | GIFT_ENABLED_SHOP_DISABLED_ENTRY_COUNT 0. |
| B3 | Retained commission snapshot after invite_info network failure permits new transfer. | Display stale snapshot with error; block new transfer/withdrawal until current eligibility and amount confirmed (backend already validates). | STALE_COMMISSION_TRANSFER_ENABLED True. |
| B4 | Price changes from 1500 to 2000, native rejects old amount, modal keeps stale ¥15.00 and confirm remains enabled. | Refresh current plan/period quote, invalidate coupon, require explicit confirmation of refreshed price; absent plan or refresh failure blocks action. | STALE_PURCHASE True ¥15.00. |
| B5 | Selected order detail fetch fails; visible error but no manual retry. | Explicit retry for detail read, no stale mutation while detail is unconfirmed, do not duplicate checkout/cancel. | ORDER_DETAIL_FAILED_RETRY_COUNT 0. |

Repro: desktop/qa/batch_audit_fixture.py (uncommitted diagnostic). All five printed findings in one exit-0 run; do not interpret successful diagnostic execution as acceptance. Convert assertions to desired behavior when fixing batch.

## Next high-priority checks
- TUN / WFP standard-user permissions: earlier tests used elevated runner only, real user is non-elevated. Isolate diagnostic from real user's network.
- Concurrent commerce reads, background payment completion and expiry; session and node refresh retry.
- Authentication fallback (OTP/CAPTCHA no bypass), status/account stale data. Avoid speculative changes.

| B6 | Wallet enabled with shop and order-history flags disabled: creating recharge order navigates to blank page, no ability to pay. | Pending recharge payment accessible with wallet, preserve historic order visibility flag. | WALLET_ONLY_PAYMENT_VISIBLE 0 (actual rendered UI, synthetic pending topup). |

B7: Existing full visual test intermittently rendered a blank page after changing theme. Instrumented actual trace confirmed set_theme(light), status(light), followed by uncaught DOMException: Failed to execute showPopover on HTMLElement: Invalid on disconnected popover elements. Root cause: toast portal target was a dialog detached before passive effect. Guard disconnected node, reparent to live target; guard cleanup. Visual rerun required.

Local repair: all B1–B6 hard assertions passed; TS/Vite build passed; security/support and exit lifecycle fixtures passed; instrumented full visual fixture with original assertions and four window sizes passed after B7 guard. No installer built. Still verify final unchanged visual fixture and isolated non-admin WFP; no live network changes.

## B8 — confirmed normal-user TUN protection blocker
2026-12-30 18:32 CST: actual current Windows token Administrator=False.
A no-filter/no-rule permission probe called FwpmEngineOpen0 with null server and RPC_C_AUTHN_WINNT, then FwpmTransactionBegin0(handle, 0). Result: open=0; begin=5 (ERROR_ACCESS_DENIED). Closed engine; no filters, firewall ACL, TUN, proxy or network changes. This is the same write transaction required by the existing C++ guard. Earlier elevated CI is not proof for ordinary launches. Microsoft access-control reference: https://learn.microsoft.com/en-us/windows/win32/fwp/access-control
Current Tauri session installs the WFP rules from the non-elevated UI after starting the privileged TUN service, so it rolls back on this error. Do not advise silently turning off protection or widen the WFP ACL. Recommended solution: move WFP ownership to the already authorized privileged TUN service, preserving its fixed filter policy, authenticated control, dynamic session lifetime, explicit stop/release and health confirmation. Verify with standard-account actual traffic in disposable Windows CI; no production network changes. This is a release gate, not yet repaired.
Full original uninstrumented visual_fixture.py passed on commit 8782358.
## B9 — known recharge trade lost during order-list failure
Reproduced with an independently enabled wallet and order-history disabled, synthetic successful create_topup, valid order_detail, failed list read. Payment dialog count=0 even though trade was known. Fixed preserving opened trade across catalog/view refresh, showing recoverable payment dialog and disabling checkout until fresh list & detail; completed history remains hidden. Hard assertion B9 PASS (same synthetic native IPC; no real order or payment), plus B1–B7 all PASS.

Unchanged full visual fixture also passed after B9. No package or remote branch push.

### Concrete B8 implementation direction (not implemented)
Retain existing C++ WFP transaction and eight IPv4/IPv6 filters; don't switch to a second WFP rules engine or add an arbitrary elevated command endpoint. The existing authenticated LocalSystem TUN service can own the WFP session through a tightly scoped, headless mode of the installed Tauri executable (fixed sibling path under verified Program Files, no arbitrary executable/arguments, no WebView startup). Control over anonymous inherited pipes, bounded request/response, fixed engage/health/release verbs; use actual installed core path, no UI credentials passed to helper. Validate safe install path and reject old/mismatched service. Dynamic session cleanup if helper/service dies; while GUI lives and main core fails, keep guard active until explicit disconnect (same semantics). On GUI crash, do not leave permanent block; bind guard ownership to verified GUI process lifetime, not the main-core PID alone. Service shutdown and normal teardown must confirm TUN stop then WFP release, preserve errors. Status distinguishes protection requested/confirmed from TUN running. Existing old Flutter core/service callers without new command remain unaffected; do not use silent fallback. Add isolated CI standard user test (nonadmin principal assert, actual same-version service installed by elevated setup, IPv4/IPv6 baseline, TUN traffic, core failure retains protection, manual disconnect, process crash cleanup, untrusted requests rejected). Do not run filter activation on user's live device. Alternative pure-Go third party WFP library reviewed; publicly exposes no atomic transaction API and latest requires Go 1.26, unlike fixed Go 1.24 build. Avoid adding it and duplicating security semantics. No new dependency added.
