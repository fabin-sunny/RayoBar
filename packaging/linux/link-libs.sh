#!/usr/bin/env bash
# Use Debian 12 import libraries just for the final link. The desktop supplies
# its own patched runtime. These files never enter the AppDir or deb payload.
set -euo pipefail
cache=target/packaging/glibc-2.36
mkdir -p "$cache"
cd "$cache"
fetch() {
    if [[ ! -f $1 ]]; then
        curl --retry 3 -fsSL "https://snapshot.debian.org/file/$2" -o "$1.part"
        echo "$3  $1.part" | sha256sum --check
        mv "$1.part" "$1"
    fi
    echo "$3  $1" | sha256sum --check
    ar p "$1" data.tar.xz | tar -xJ
}
# SHA-256 values from the signed bookworm archive for 2.36-9+deb12u14.
fetch libc6.deb c534c6c7f912b61ca26b7cf4082235a0343b8751 ba4f88f73dbc3ae9055f3c20f4523bfdbaf1ad13ff95e258924f77d20b4fbedf
fetch libc6-dev.deb d609b4707ac7cb95b042958e54fec4d78596ecfc 0218fc2befcd784c1b0c6292c0a137ce89fad054efaa579ad083bee0f2c01aae
mkdir -p link
ln -sfn ../lib/x86_64-linux-gnu/libm.so.6 link/libm.so
cat >link/libc.so <<END
OUTPUT_FORMAT(elf64-x86-64)
GROUP ( "$PWD/lib/x86_64-linux-gnu/libc.so.6" "$PWD/usr/lib/x86_64-linux-gnu/libc_nonshared.a" AS_NEEDED ( "$PWD/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2" ) )
END
