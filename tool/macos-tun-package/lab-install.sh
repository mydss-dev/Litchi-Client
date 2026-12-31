#!/usr/bin/env bash
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || exit 1
tauri=0
if [[ "${1:-}" == --tauri ]];then
    tauri=1;shift
    [[ $# = 2 && -d "$1" && -x "$2" ]] || exit 2
else
    [[ $# = 2 && -x "$1" && -x "$2" ]] || exit 2
fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
app="/Library/Application Support/Litchi Preview.app"
plist="/Library/LaunchDaemons/com.litchi.client.preview.tun.plist"
sock="/Library/Litchi Preview Runtime/tun.sock"
support="/Library/Application Support"
label="system/com.litchi.client.preview.tun"
# CI changes only the disposable lab parent permission when stock VM generic
# parent mode is group writable. Production preinstall explicitly refuses it.
test ! -e "/Library/Litchi Preview Runtime" && test ! -e "$app" && test ! -e "$plist" && test ! -e "$sock"
if sudo launchctl print "$label" >/dev/null 2>&1; then
    echo "Prior lab daemon still registered" >&2
    exit 1
fi
mode="$(stat -f %Lp "$support")"
cleanup() {
    sudo launchctl bootout "$label" 2>/dev/null || true
    for n in {1..20}; do
        if ! sudo launchctl print "$label" >/dev/null 2>&1; then break; fi
        sleep 0.5
    done
    if sudo launchctl print "$label" >/dev/null 2>&1; then
        echo "Disposable lab daemon teardown not confirmed" >&2
        exit 1
    fi
    sudo rm -f "$sock" "$plist" "/Library/Litchi Preview Runtime/tun.lock"
    sudo rmdir "/Library/Litchi Preview Runtime" 2>/dev/null || true
    sudo rm -rf "$app"
    sudo pkgutil --forget com.litchi.client.preview.tun.package >/dev/null 2>&1 || true
    sudo chmod "$mode" "$support"
    rm -rf "$tmp"
}
trap cleanup EXIT
sudo chmod go-w "$support"
stage="$tmp/Litchi Preview.app"
if [[ "$tauri" == 1 ]]; then
    /usr/bin/ditto "$1" "$stage"
else
mkdir -p "$stage/Contents/MacOS" "$stage/Contents/Resources"
cp "$1" "$stage/Contents/Resources/litchi-core"
cp "$2" "$stage/Contents/MacOS/litchi-desktop-preview"
cat > "$stage/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.litchi.client.preview</string>
<key>CFBundleExecutable</key><string>litchi-desktop-preview</string>
<key>CFBundleName</key><string>Litchi Preview</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundleVersion</key><string>1</string>
</dict></plist>
PLIST
fi
LITCHI_MAC_TUN_PACKAGE_LAB=1 "$here/build.sh" "$stage" "$tmp/Litchi.pkg"
if ! sudo installer -verboseR -pkg "$tmp/Litchi.pkg" -target /; then
    echo "Installer failed; captured package diagnostics (isolated runner)" >&2
    sudo tail -n 90 /var/log/install.log >&2 || true
    for item in "$app" "$plist" "$sock"; do /bin/ls -ld "$item" 2>/dev/null || true; done
    sudo launchctl print "$label" >&2 || true
    exit 1
fi
test -S "$sock"
test "$(/usr/bin/stat -f %u "$sock")" = 0
sudo launchctl print "$label" >/dev/null
/usr/bin/codesign --verify --strict --deep "$app"
if [[ "$tauri" == 1 ]];then
    # Validate actual packaged binary/resources, then replace only the lab
    # app executable with the test harness from the same exact Rust source;
    # kernel-authenticated IPC accepts the fixed root-owned installed path.
    test "$("$app/Contents/Resources/litchi-core" version)" = 1.13.13
    sudo install -o root -g wheel -m 0755 "$2" "$app/Contents/MacOS/litchi-desktop-preview"
    "$app/Contents/MacOS/litchi-desktop-preview" tests::actual_macos_installed_tun_session --ignored --exact
else
    "$app/Contents/MacOS/litchi-desktop-preview"
fi
# An abnormal daemon exit must leave neither a dead listener nor a
# permanently unavailable TUN. The root-owned lock is persistent.
old_pid="$(sudo launchctl print "$label" | awk '/^[[:space:]]*pid = / {print $3;exit}')"
test -n "$old_pid"
sudo kill -KILL "$old_pid"
new_pid=""
for n in {1..40}; do
    new_pid="$(sudo launchctl print "$label" | awk '/^[[:space:]]*pid = / {print $3;exit}')"
    if [[ -n "$new_pid" && "$new_pid" != "$old_pid" && -S "$sock" ]]; then break; fi
    sleep 0.5
done
test -n "$new_pid" && test "$new_pid" != "$old_pid"
if [[ "$tauri" == 1 ]];then
    "$app/Contents/MacOS/litchi-desktop-preview" tests::actual_macos_installed_tun_session --ignored --exact
else
    "$app/Contents/MacOS/litchi-desktop-preview"
fi
# Reinstall must fail closed without replacing the existing verified daemon.
if sudo installer -pkg "$tmp/Litchi.pkg" -target /; then
    echo "Unexpected silent package replacement" >&2
    exit 1
fi
sudo launchctl print "$label" >/dev/null
if [[ "$tauri" == 1 ]];then
    "$app/Contents/MacOS/litchi-desktop-preview" tests::actual_macos_installed_tun_session --ignored --exact
else
    "$app/Contents/MacOS/litchi-desktop-preview"
fi
