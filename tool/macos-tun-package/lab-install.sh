#!/usr/bin/env bash
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || exit 1
[[ $# = 2 && -x "$1" && -x "$2" ]] || exit 2
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
app="/Library/Application Support/Litchi Preview.app"
plist="/Library/LaunchDaemons/com.litchi.client.preview.tun.plist"
sock="/private/var/run/litchi-preview-tun.sock"
support="/Library/Application Support"
label="system/com.litchi.client.preview.tun"
# CI changes only the disposable lab parent permission when stock VM generic
# parent mode is group writable. Production preinstall explicitly refuses it.
test ! -e "$app" && test ! -e "$plist" && test ! -e "$sock"
mode="$(stat -f %Lp "$support")"
cleanup() {
    sudo launchctl bootout "$label" 2>/dev/null || true
    sleep 1
    sudo rm -f "$sock" "$plist"
    sudo rm -rf "$app"
    sudo pkgutil --forget com.litchi.client.preview.tun.package >/dev/null 2>&1 || true
    sudo chmod "$mode" "$support"
    rm -rf "$tmp"
}
trap cleanup EXIT
sudo chmod go-w "$support"
stage="$tmp/Litchi Preview.app"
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
LITCHI_MAC_TUN_PACKAGE_LAB=1 "$here/build.sh" "$stage" "$tmp/Litchi.pkg"
sudo installer -pkg "$tmp/Litchi.pkg" -target /
test -S "$sock"
test "$(/usr/bin/stat -f %u "$sock")" = 0
sudo launchctl print "$label" >/dev/null
/usr/bin/codesign --verify --strict --deep "$app"
"$app/Contents/MacOS/litchi-desktop-preview"
# Reinstall must fail closed without replacing the existing verified daemon.
if sudo installer -pkg "$tmp/Litchi.pkg" -target /; then
    echo "Unexpected silent package replacement" >&2
    exit 1
fi
sudo launchctl print "$label" >/dev/null
"$app/Contents/MacOS/litchi-desktop-preview"
