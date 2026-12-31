#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="$root/desktop/src-tauri"
version="$(sed -n 's/^SING_BOX_VERSION=v\{0,1\}//p' "$root/tool/core_versions.env" | head -n 1)"
test -n "$version"
mkdir -p "$out/binaries" "$out/icons"
case "$(uname -m)" in
  arm64) arch=arm64 ;;
  x86_64) arch=amd64 ;;
  *) echo "Unsupported Mac architecture" >&2; exit 1 ;;
esac
(
  cd "$root/core/singbox"
  CGO_ENABLED=1 GOOS=darwin GOARCH="$arch" go build -trimpath \
    -tags with_clash_api,with_quic,with_utls,with_wireguard \
    -ldflags="-s -w -X github.com/sagernet/sing-box/constant.Version=$version" -o "$out/binaries/litchi-core" .
)
test "$("$out/binaries/litchi-core" version)" = "$version"
source="$root/macos/Runner/Assets.xcassets/AppIcon.appiconset"
temp="$(mktemp -d)"
trap 'rm -rf "$temp"' EXIT
mkdir "$temp/Litchi.iconset"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$source/app_icon_1024.png" --out "$temp/Litchi.iconset/icon_${size}x${size}.png" >/dev/null
  double=$((size*2))
  sips -z "$double" "$double" "$source/app_icon_1024.png" --out "$temp/Litchi.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$temp/Litchi.iconset" -o "$out/icons/icon.icns"
cp "$source/app_icon_32.png" "$out/icons/icon.png"
