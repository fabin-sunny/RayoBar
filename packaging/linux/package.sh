#!/usr/bin/env bash
# Build only from the repository root. Use a fresh staging area per invocation.
set -euo pipefail
cd "$(dirname "$0")/../.."
[[ $(uname -m) == x86_64 ]]
if [[ ${1:-} != --no-build ]]; then
    bash packaging/linux/link-libs.sh
    cargo rustc --locked --release -p rayobar-app --bin rayobar -- \
        -Copt-level=s -Lnative="$PWD/target/packaging/glibc-2.36/link"
fi
# Fail the release if a new dependency imports a symbol newer than our baseline.
highest=$(objdump -T target/release/rayobar | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)
if [[ $(printf '%s\n' GLIBC_2.36 "$highest" | sort -V | tail -1) != GLIBC_2.36 ]]; then
    echo "Unexpected glibc requirement $highest" >&2
    exit 1
fi
mkdir -p dist
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
root=$stage/RayoBar
install -Dm755 target/release/rayobar "$root/usr/bin/rayobar"
install -Dm644 packaging/linux/rayobar.desktop "$root/usr/share/applications/rayobar.desktop"
install -Dm644 packaging/linux/rayobar.service "$root/usr/lib/systemd/user/rayobar.service"
install -Dm644 -t "$root/usr/share/doc/rayobar" LICENSE-MIT LICENSE-APACHE README.md
install -Dm644 assets/icons/rayobar-256.png "$root/usr/share/icons/hicolor/256x256/apps/rayobar.png"
tar -czf dist/RayoBar-linux-x86_64.tar.gz -C "$stage" RayoBar
cargo deb --locked -p rayobar-app --no-build --no-strip -o dist/rayobar_amd64.deb
cp assets/icons/rayobar-256.png "$root/rayobar.png"
ln -s rayobar.png "$root/.DirIcon"
cp packaging/linux/rayobar.desktop "$root/"
ln -s usr/bin/rayobar "$root/AppRun"
runtime=()
if [[ -n ${APPIMAGE_RUNTIME:-} ]]; then runtime=(--runtime-file "$APPIMAGE_RUNTIME"); fi
ARCH=x86_64 "${APPIMAGETOOL:-appimagetool}" --appimage-extract-and-run "${runtime[@]}" -n "$root" "$PWD/dist/RayoBar-x86_64.AppImage"
