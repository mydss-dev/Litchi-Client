# Windows functional audit — 2026-12-31

Baseline `8562499d0927765740381660dff7f4255ed48aa2` contains yesterday's nine fixes and exact Windows WFP acceptance. This branch extends that tree; do not overwrite the locally reviewed UI checkout or merge main automatically. No installer built or deployed.

## Confirmed issues and corrections

- C1: Periodic ticket list refresh could silently select a different ticket while a reply draft remained open. Baseline renderer showed ticket 19 while draft for ticket 18 remained. Pin the dialog to its explicitly opened ID; if the list no longer confirms that ticket, do not allow mutation. Closing/reopening a conversation remains explicit.
- C2: A reply whose transport outcome was unknown immediately allowed the same reply to be sent again. Baseline renderer showed enabled send after a reported unknown result. Require explicit conversation review before sending a new reply; preserve the unconfirmed marker by ticket ID within the session.
- C3: Switching payment channel could leave the previous QR visible under a new amount/channel. Bind displayed QR to exact trade, payment method and quoted amount; clear it on channel changes. No payment is performed in the fixture.
- Excluded candidate C4: existing acceptance establishes that the reopened reminder shows the total actual unpaid count, including previously dismissed orders. Preserve that behavior and its original test; dismissal suppresses only the banner, not the actual unpaid count.

## Evidence

`npm run build` passed (TypeScript + Vite). `batch2_fixture.py` C1–C3 passed; original total-unpaid-count semantics retained against production renderer, Chromium with disposable synthetic IPC and no external network or payment. Previous `batch_audit_fixture.py` B1–B7/B9, `security_support_lifecycle_fixture.py` and `exit_lifecycle_fixture.py` passed after C1–C3. Native code unchanged from yesterday's verified WFP tree. No live Windows network changes, live payment, or IPv6 claims. Final installer test remains a separate gate.
