#!/bin/sh
# Lay out an installed Fily under $1 with the prefix /usr, from a release build (target/release/fily).
# The release tarball and the Arch Linux package (packaging/arch/PKGBUILD) are made from this tree.
set -eu
dest=${1:?usage: stage.sh DEST}
cd "$(dirname "$0")/.."

install -Dm755 target/release/fily "$dest/usr/bin/fily"
install -Dm644 assets/fily.desktop "$dest/usr/share/applications/fily.desktop"
install -Dm644 assets/logo.svg "$dest/usr/share/icons/hicolor/scalable/apps/fily.svg"
install -Dm644 assets/fily.portal "$dest/usr/share/xdg-desktop-portal/portals/fily.portal"
for name in org.freedesktop.impl.portal.desktop.fily org.freedesktop.FileManager1; do
  install -Dm644 "assets/$name.service" "$dest/usr/share/dbus-1/services/$name.service"
done
install -Dm644 LICENSE "$dest/usr/share/licenses/fily/LICENSE"
