# Android native preview

This entry reuses `desktop/native` signed panel, account, catalog, payment,
security, support, metadata and subscription logic. A Tauri Android plugin
runs pinned libbox in a foreground VpnService after native user consent.
No Flutter runtime and no raw bearer tokens, node credentials or controller
secrets cross WebView IPC. Android Keystore protects saved sessions.

Run `tool/build_libbox_android.sh` with the pinned SDK/NDK; copy its AAR
into `desktop/android-bridge/android/libs`. From `desktop`, run npm ci
and build. From `desktop/android-app`, initialize Tauri android, copy
the same AAR to the generated app/libs and add its Gradle implementation
dependency before `npm run tauri -- android build --debug --apk`.

The preview package ID is deliberately separate from the published Flutter
package. Android app distribution and signing migration remain out of scope
until acceptance. DNS changes require disconnect until safe Android TUN
replacement is verified. Node delay measurement uses its authenticated HTTP delay controller rather
than TCP ping. Disconnected probes start a temporary libbox without a TUN
or mixed listener; they never ask for VPN permission.
App reports no kill switch while Android always-on lockdown is unsupported
and unverified. Raw TUN readiness is not advertised as verified internet exit.
No test fixture claims real IPv6 egress, battery lifecycle, payment, or
production account acceptance without actual device evidence.
