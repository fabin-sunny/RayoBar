#!/usr/bin/env bash
# Build only from the repository root. Use a fresh staging area per invocation.
set -euo pipefail
cd "$(dirname "$0")/../.."
[[ $(uname -m) == x86_64 ]]
if [[ ${1:-} != --no-build ]]; then cargo build --release --locked -p rayobar-app; fi
mkdir -p dist
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
root=$stage/RayoBar
install -Dm755 target/release/rayobar "$root/usr/bin/rayobar"
install -Dm644 packaging/linux/rayobar.desktop "$root/usr/share/applications/rayobar.desktop"
install -Dm644 packaging/linux/rayobar.service "$root/usr/lib/systemd/user/rayobar.service"
install -Dm644 -t "$root/usr/share/doc/rayobar" LICENSE-MIT LICENSE-APACHE README.md
install -Dm644 assets/icons/rayobar.svg "$root/usr/share/icons/hicolor/scalable/apps/rayobar.svg"
tar -czf dist/RayoBar-linux-x86_64.tar.gz -C "$stage" RayoBar
cargo deb --locked -p rayobar-app --no-build --no-strip -o dist/rayobar_amd64.deb
cp assets/icons/rayobar.svg "$root/"
ln -s rayobar.svg "$root/.DirIcon"
cp packaging/linux/rayobar.desktop "$root/"
ln -s usr/bin/rayobar "$root/AppRun"
runtime=()
if [[ -n ${APPIMAGE_RUNTIME:-} ]]; then runtime=(--runtime-file "$APPIMAGE_RUNTIME"); fi
ARCH=x86_64 "${APPIMAGETOOL:-appimagetool}" --appimage-extract-and-run "${runtime[@]}" -n "$root" "$PWD/dist/RayoBar-x86_64.AppImage"
