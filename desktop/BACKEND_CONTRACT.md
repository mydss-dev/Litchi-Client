# Rust-Xboard API contract and parity audit

Authority: mydss-dev/Rust-Xboard main `2a2535f003141f1c8b24dea3eb7620a9cb7397b2`; generated openapi.json checked against crates/api/src/routes and actual core services. Legacy Flutter is only a reference for existing workflows. Keep the backend unchanged unless a reproducible defect justifies a separate fix.

All paths below use /api/v1. Authentication is the actual Bearer value returned by login. JSON APIs use status="success" with non-null data, except explicitly documented endpoint response shapes (e.g. checkout and pagination). Do not force a generic wrapper on those.

| Client workflow | Rust-Xboard route and method | Acceptance |
|---|---|---|
| Password auth | GET /guest/comm/config; POST /passport/auth/login; POST /passport/auth/loginTwoFactor | Guest is_captcha, explicit CAPTCHA challenge/token when required, session only after backend confirms authenticated |
| Registration/reset | POST /passport/auth/register; POST /passport/comm/sendEmailVerify; POST /passport/auth/forget | Email/invite/CAPTCHA conditional from actual guest configuration; no forced disabled fields |
| Mail/quick login | POST /passport/auth/loginWithMailLink; GET /passport/auth/token2Login; POST /user/getQuickLoginUrl | Feature gate, one-time token and 2FA, no secret in logs |
| Account and usage | GET /user/info; GET /user/getSubscribe; GET /user/getStat; GET /user/stat/getTrafficLog; GET /user/server/fetch | Plan, expiry, bytes, reset; actual native subscription via data.subscribe_url; metadata never replaces outbound |
| Notices/docs | GET /user/notice/fetch; GET /user/notice/popup; GET /user/knowledge/getCategory; GET /user/knowledge/fetch | Pagination, popup policy, no fake data |
| Plans/orders | GET /user/plan/fetch; POST /user/coupon/check; POST /user/order/save; GET /user/order/fetch; GET /user/order/detail; GET /user/order/getPaymentMethod; POST /user/order/checkout; GET /user/order/check; POST /user/order/cancel | Real period availability, currency/minor units, fees, credits, state transitions, explicit errors |
| Balance top-up | POST /user/order/topup with amount_cents; reuse checkout/check | ¥1–¥10,000 backend validation, no plan entitlement, pending order exclusion; payment fixture only |
| Invite | GET /user/invite/fetch; GET /user/invite/save; GET /user/invite/details; POST /user/transfer; POST /passport/comm/pv | Real statistics, create code only by explicit action; balance transfer only with user action |
| Gift card | GET /user/gift-card/types; POST /user/gift-card/check; POST /user/gift-card/redeem; GET /user/gift-card/history; GET /user/gift-card/detail | Preview/redeem/history, respect eligibility and errors, no old redeem alias |
| Tickets | GET /user/ticket/fetch; POST /user/ticket/save; POST /user/ticket/reply; POST /user/ticket/upload; POST /user/ticket/close; POST /user/ticket/withdraw | Status mapping, conditional image upload, close/withdraw policy |
| Account security | POST /user/changePassword; POST /user/update; GET /user/resetSecurity; GET /user/getActiveSession; POST /user/removeActiveSession; GET /user/checkLogin | Real session row and current session distinction; never call login sessions live network devices |
| Telegram | GET /user/telegram/getBotInfo | Existing bot information only; no unlink endpoint |

## Confirmed differences found while comparing legacy code

1. **Balance top-up is now a real existing Rust-Xboard feature.** Old `lib/config/panel_backend.dart` disables recharge for XBoard; old Flutter `submitRechargeOrder` uses order/save with period=deposit. Current Rust service `crates/api/src/routes/user.rs:331` and `crates/core/src/services/order.rs:2860` implement order/topup with amount_cents and actual frontend recharge page. P2 should mirror the existing current feature, respecting configured product feature gates, not introduce a new backend route.
2. **Auth condition mismatch.** Old Flutter password login sends only email/password, while Rust `LoginRequest` accepts CAPTCHA fields and `LoginResponse` can require 2FA. Current P1 implements the actual 2FA exchange and refuses unsupported CAPTCHA rather than pretending success. CAPTCHA UI still to be completed when full auth features are migrated; it must follow backend configuration.
3. **Three old paths absent from current API.** `/user/redeemgiftcard` and `/user/unbindTelegram` are explicitly Xiao-V2Board-only; do not bring them back. `/user/login/log` is an old unused Flutter method, with no caller found. Current account session API is distinct.
4. Old `onlineDevices` derives aliveIp and deviceLimit from subscription; current `UserSubscribeDto` returns device_limit but no aliveIp. Active login sessions are not online proxy-device counts. Do not show a guessed active-device count.
5. Gift card redemption, top-up and other money-affecting paths are verified through isolated backend/DB and UI flows, never by mutating live customer accounts.

These are confirmed client gaps/semantic differences, not evidence of a Rust backend fault. Backend defects should be reproduced and classified separately rather than silently worked around. The complete route DTO/error matrix remains part of P2 before code for each workflow.

## Session restoration and revocation

Native persistence stores only the confirmed Bearer and exact signed API base under current-user Windows DPAPI, never the password. Restoration re-verifies the signed configuration and requires the original base to remain present before sending credentials, then calls authenticated GET /user/checkLogin. The current backend returns HTTP 403 with status=fail and message=未登录或登陆已过期 for invalid/revoked sessions (AuthService::verify_user_bearer); a generic gateway 403 or transport failure is not proof of expiry. On explicit logout, local storage is cleared and the currently authenticated session is identified via GET /user/getActiveSession (is_current), then revoked using POST /user/removeActiveSession with session_id. A failed server revoke is reported as unconfirmed, not as success. Other sessions are untouched.

## Commerce acceptance

The native client uses backend plan prices in minor units and the available period keys. Coupon checks call /user/coupon/check; purchase rechecks plan price, then explicitly creates an order with /user/order/save. Top-up uses amount_cents on /user/order/topup. Actual stored order rows and server status power the workflow. Before checkout, verify pending order detail and freshly enabled payment method, compare integer half-up fee quote against the user's displayed payable, then send trade_no/method once. Bare PaymentPayResult type -1/true is handled separately from envelope APIs; type 0 is rendered locally using the same QR package as Rust-Xboard's web client; type 1 validates HTTPS and opens the system browser, not the authenticated WebView. The gateway result never proves payment. Failed or uncertain requests refresh actual orders instead of replaying automatically. QA fixture uses real DB balance deduction/refund and a generated EPay link pointed at example.com, never navigates it or makes a real payment.

## Registration and password recovery

The actual guest config has integer flags is_email_verify/is_invite_force/is_captcha, email_whitelist_suffix (0 or a list), captcha_type, app_url and tos_url. A signed API base is selected before credential/verification-code POSTs and retained for the flow. The backend's sendEmailVerify returns data:true only after real SMTP transport succeeds; registration returns AuthDataResponse (not LoginResponse) and the user-confirmed Bearer is saved through DPAPI. Forget password is POST /passport/auth/forget with required six-digit email_code and returns data:true. Captcha is checked at sendEmailVerify, and at register if email verification is disabled. Reset itself relies on the one-time email code. Native interactive CAPTCHA is not accepted yet; the user may open the existing configured official website for account recovery/registration, without pretending a website session logs the desktop in. An enabled CAPTCHA blocks desktop password login and mail send; real missing-token failure is tested. A provider-authorized desktop origin or an approved browser-to-app session handoff is needed for full native CAPTCHA support.
