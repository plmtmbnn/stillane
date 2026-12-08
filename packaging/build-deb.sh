#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
if [ "$(dpkg --print-architecture)" != amd64 ]; then
    echo "Build the Ubuntu preview on an amd64 host." >&2
    exit 1
fi

version=$(sed -n 's/^version = "\([^"]*\)"[[:space:]]*$/\1/p' Cargo.toml)
if [ -z "$version" ]; then
    echo "Could not read the Stillane version from Cargo.toml." >&2
    exit 1
fi

cargo build --release --locked
package=$(mktemp -d)
trap 'rm -rf -- "$package"' EXIT
app_id=com.github.plmtmbnn.stillane
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/stillane" "$package/usr/bin/stillane"
install -Dm644 "packaging/$app_id.desktop" "$package/usr/share/applications/$app_id.desktop"
install -Dm644 ui/stillane.png "$package/usr/share/icons/hicolor/512x512/apps/$app_id.png"

mkdir -p "$package/DEBIAN" dist
cat > "$package/DEBIAN/control" <<EOF
Package: stillane
Version: $version
Section: net
Priority: optional
Architecture: amd64
Maintainer: Stillane contributors
Depends: libc6, libgcc-s1, libfontconfig1, libwayland-client0, libwayland-cursor0, libxkbcommon0
Description: Live download and upload monitor
 Shows current Wi-Fi and Ethernet rates in a desktop window, compact
 widget, or system tray.
EOF

dpkg-deb --root-owner-group --build "$package" "dist/stillane_${version}_amd64.deb"
