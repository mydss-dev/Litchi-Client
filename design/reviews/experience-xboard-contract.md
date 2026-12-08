# Loading, motion and XBoard implementation contract

Approved scope: client changes requested on 2026-12-07. Preserve the current
brand, map, navigation and existing edits. No production deployment.

## Data states

| State | Presentation |
| --- | --- |
| Initial request, no usable data | Content-shaped skeleton; navigation stays available |
| Refresh with cached data | Keep content, drafts, focus and scroll; local busy feedback |
| Successful empty response | Empty state explaining the next action |
| Error without data | Persistent error and retry; never a fabricated zero balance |
| Error with cached data | Keep content and show a persistent retry notice |

Skeletons use one clock per loading region, 1400 ms subtle shimmer. Reduce
Motion, high contrast, disabled tickers and paused app use static placeholders.
Data replaces placeholders immediately. Amounts always show actual values.

## Startup and interaction

Render a bundled-brand Flutter frame before remote configuration or avatar
downloads. Configuration signature/rollback verification still completes before
constructing AppController or its API. Preserve single-instance, saved desktop
bounds and silent launch. Display real preparation stages and retry on failure.
Use a 280 ms small brand settle and 180 ms stage fade, without minimum dwell.
Reduced Motion uses static branding and immediate handoff. No fake percentages.
Modal/form state survives accessibility-setting changes. Loading controls are
single-flight; important failures remain visible and have retry.

## Backend contract

Source: https://github.com/mydss-dev/Xboard
Commit: b85bea16d0892decb4796352e92a431c173b6134

Keep `/api/v1`; v2 is not a complete replacement API. Use form POSTs for XB.

| Capability | XBoard contract |
| --- | --- |
| Gift redemption | POST user/gift-card/redeem; `code`, 8–32 chars |
| Telegram bot/binding | GET user/telegram/getBotInfo; no client unlink route |
| Balance/commission | Show wallet; retain transfer and withdrawal |
| Recharge | Unsupported deposit period; suppress UI and reject before request |
| Plans/orders | Legacy period keys and cents already supplied by resources |
| Traffic | user/info lacks u/d; merge with getSubscribe, retain known values |
| Response | status=success/fail, message, data; fail must throw without code |

Keep Xiao-V2Board endpoints and signed configuration overrides compatible.
`config.xboard.example.json` is a configuration template, not an installed or
signed production configuration. No claim of live compatibility until a target
site and test account are supplied and real flows are exercised.

### Live read-only verification, 2026-12-07

Target supplied by the user: https://api-xiao.top. The client's actual
ApiClient + PanelApi chain successfully read guest configuration, logged in,
and parsed account, subscription, 3 plans, 2 orders, 2 payment methods,
wallet configuration, 5 invitation codes, empty invitation history, 7 traffic
records, 7 tickets, 4 server metadata entries and 4 sing-box subscription nodes.
Telegram bot lookup returned HTTP 400 / status=fail on a separate authenticated
probe; the cause needs server investigation. Do not claim Telegram is working.

`config.xboard.api-xiao.example.json` is a ready-to-review payload for this
target and hides Telegram until its service is repaired. It does not alter the
current signed remote configuration. Before publishing, merge these fields into
the existing payload, preserve branding and other fields, increase the existing
config_version (do not overwrite it with this example's 1), sign with the
existing configuration key, then verify the fetched signed payload.

No orders, payments, gifts, withdrawals, invitations or tickets were created,
cancelled or changed during this verification. Credentials and session tokens
were held only in the test process and omitted from saved results.

## Acceptance

API request/response contract tests; no-cache/cache/error transitions;
320 px phone at 200% text and keyboard; light/dark phone/desktop renders;
reduced-motion and ticker cleanup; existing interaction regressions and analyze.
Native cold-launch/GPU, screen-reader and live payment verification remain
separate from widget tests.
