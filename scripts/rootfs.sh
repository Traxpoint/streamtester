#!/bin/sh
# Stellt ein minimales Wurzelverzeichnis zusammen: Programme + genau die benötigten Bibliotheken.
# Aufruf: rootfs.sh <ziel> <programm>...
set -eu
root=$1; shift
mkdir -p "$root/usr/bin" "$root/data" "$root/testdaten" "$root/etc" "$root/tmp"
for bin in "$@"; do
  cp "$bin" "$root/usr/bin/"
  if ldd "$bin" | grep 'not found'; then echo "Bibliothek fehlt für $bin" >&2; exit 1; fi
  ldd "$bin" | awk '$2 == "=>" { print $3 } $1 ~ /^\// { print $1 }' | while read -r lib; do
    mkdir -p "$root$(dirname "$lib")"
    cp -Ln "$lib" "$root$lib"
  done
done
# Bibliotheken, die in Unterordnern liegen (blas, lapack, pulseaudio …), findet der Lader über ld.so.cache
cp -r /etc/ld.so.conf /etc/ld.so.conf.d "$root/etc/"
ldconfig -r "$root"
echo 'streamtest:x:10001:10001::/data:/nonexistent' > "$root/etc/passwd"
echo 'streamtest:x:10001:' > "$root/etc/group"
chown -R 10001:10001 "$root/data"
chmod 1777 "$root/tmp"
