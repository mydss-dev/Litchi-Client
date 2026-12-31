#!/usr/bin/env bash
set -euo pipefail
# A package can be built unsigned only for disposable lab installation.
# Production build requires existing explicitly supplied identities, checks
# both signatures, and never auto-creates/downloads a certificate.
if [[ $# != 2 ]];then echo 'usage: build.sh <signed-app-bundle> <output.pkg>' >&2;exit 2;fi
app="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
out="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
[[ -d "$app" && -x "$app/Contents/Resources/litchi-core" && -x "$app/Contents/MacOS/litchi-desktop-preview" ]] || exit 1
source="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
temp="$(mktemp -d)"
trap 'rm -rf "$temp"' EXIT
mkdir -p "$temp/root/Library/Application Support" "$temp/root/Library/LaunchDaemons"
stage="$temp/root/Library/Application Support/Litchi Preview.app"
/usr/bin/ditto "$app" "$stage"
plist="$temp/root/Library/LaunchDaemons/com.litchi.client.preview.tun.plist"
/bin/cp "$source/daemon/com.litchi.client.preview.tun.plist" "$plist"
/bin/chmod 644 "$plist"
# Preserve executable flags, but eliminate group/world write from every staged
# file/directory. Do not follow symlinks. Root ownership applied by pkgbuild.
# Do not place user-writable parent directory metadata in the package payload.
# pkgbuild's recommended ownership maps system locations appropriately; script
# preflight rejects unsafe existing ancestors. Only Litchi's own tree is hardened.
find "$stage" \( -type d -o -type f \) -exec chmod go-w {} +
# This daemon authenticates an exact root-owned path. macOS Installer must
# never relocate our component by matching the bundle identifier of the
# source build, a portable copy, or another installed preview.
components="$temp/components.plist"
/usr/bin/pkgbuild --analyze --root "$temp/root" "$components"
/usr/libexec/PlistBuddy -c 'Set :0:BundleIsRelocatable false' "$components"
/usr/libexec/PlistBuddy -c 'Set :0:BundleHasStrictIdentifier true' "$components"
/usr/libexec/PlistBuddy -c 'Print :0:RootRelativeBundlePath' "$components" | /usr/bin/grep -Fx 'Library/Application Support/Litchi Preview.app'
if [[ "${LITCHI_MAC_TUN_PACKAGE_LAB:-}" == 1 && "${GITHUB_ACTIONS:-}" == true ]];then
    /usr/bin/codesign --force --sign - "$stage/Contents/Resources/litchi-core"
    /usr/bin/codesign --force --deep --sign - "$stage"
    /usr/bin/codesign --verify --deep --strict "$stage"
    /usr/bin/pkgbuild --root "$temp/root" --component-plist "$components" --ownership recommended --scripts "$source/scripts" --identifier com.litchi.client.preview.tun.package --version 0.1.0 --install-location / "$out"
else
    [[ -n "${LITCHI_MAC_APPLICATION_IDENTITY:-}" && -n "${LITCHI_MAC_INSTALLER_IDENTITY:-}" ]] || {
       echo "Existing Developer ID Application and Installer identities are required; no package released." >&2;exit 3;
    }
    /usr/bin/codesign --force --options runtime --timestamp --sign "$LITCHI_MAC_APPLICATION_IDENTITY" "$stage/Contents/Resources/litchi-core"
    /usr/bin/codesign --force --options runtime --timestamp --sign "$LITCHI_MAC_APPLICATION_IDENTITY" "$stage"
    /usr/bin/codesign --verify --deep --strict "$stage"
    /usr/bin/pkgbuild --root "$temp/root" --component-plist "$components" --ownership recommended --scripts "$source/scripts" --identifier com.litchi.client.preview.tun.package --version 0.1.0 --install-location / --sign "$LITCHI_MAC_INSTALLER_IDENTITY" "$out"
    /usr/sbin/pkgutil --check-signature "$out"
    echo "Package signed. Notarization and staple must complete before public release." >&2
fi
