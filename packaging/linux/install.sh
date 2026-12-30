#!/bin/sh
# Installs AppleII-Rust from the extracted tarball into PREFIX (default ~/.local).
set -e
here=$(cd "$(dirname "$0")" && pwd)
prefix=${PREFIX:-$HOME/.local}
install -Dm755 "$here/apple2-rust" "$prefix/bin/apple2-rust"
mkdir -p "$prefix/share"
cp -r "$here/share/." "$prefix/share/"
mkdir -p "$prefix/share/apple2-rust/disks"
# An update must not overwrite a disk the user has written to.
for d in "$here/disks/"*; do
  [ -e "$prefix/share/apple2-rust/disks/${d##*/}" ] || cp "$d" "$prefix/share/apple2-rust/disks/"
done
command -v update-desktop-database >/dev/null && update-desktop-database "$prefix/share/applications" || true
command -v update-mime-database >/dev/null && update-mime-database "$prefix/share/mime" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -qt "$prefix/share/icons/hicolor" 2>/dev/null || true
echo "Installed to $prefix (make sure $prefix/bin is in PATH)"
