#!/usr/bin/env bash
# Builds vpn4hound-server or vpn4hound-cli as a .deb from the committed tree (git HEAD).
# Usage: packaging/build_deb.sh server|cli VERSION OUTDIR
#
# Both are single Rust executables in /usr/bin, built for the architecture of this computer. They need the glibc of
# this computer or newer: packaging/build_packages.sh builds them in Debian 12, for Ubuntu 22.04 and later.
# A .tar.gz with the executable is left next to the .deb, for systems without apt.
set -euo pipefail
component=${1:?server|cli} version=${2:?version} out=${3:?outdir}
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "bad version: $version" >&2; exit 1; }
root=$(git rev-parse --show-toplevel)
here="$root/packaging"
case "$component" in
  server) pkg=vpn4hound-server exe=Vpn4HoundServer
          extra=", iproute2, iptables, libsqlite3-0"
          recommends="sudo"
          summary="Vpn4Hound VPN server, traffic inspection and web control panel"
          details=" Isolated post-quantum (X25519 + ML-KEM-768) UDP VPN server with capture,
 inspection and a loopback web control panel. Run vpn4hound-server (or the
 desktop launcher): it asks for sudo and prints the panel URL." ;;
  cli)    pkg=vpn4hound-cli exe=Vpn4HoundCli
          extra=""
          recommends="sudo, systemd-resolved"
          summary="Vpn4Hound full-tunnel VPN client"
          details=" Linux client for the Vpn4Hound server: post-quantum (X25519 + ML-KEM-768)
 handshake, full IPv4 tunnel with temporary policy routing, optional SOCKS mode." ;;
  *) echo "unknown component: $component" >&2; exit 1 ;;
esac

arch=$(dpkg --print-architecture)
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
mkdir -p "$out"; out=$(cd "$out" && pwd)
git -C "$root" archive HEAD | tar -x -C "$work"
mkdir -p "$work/pkg/usr/bin" "$work/pkg/DEBIAN" "$work/pkg/usr/share/doc/$pkg"

# The shared target directory only caches dependencies; the sources come from HEAD.
(cd "$work" && VPN4HOUND_VERSION=$version CARGO_TARGET_DIR="$root/target/deb" cargo build --quiet --locked --release -p "$pkg")
install -m0755 "$root/target/deb/release/$exe" "$work/pkg/usr/bin/$exe"
# The command has the name of the package; the file keeps its old name for the units and panels already installed.
ln -s "$exe" "$work/pkg/usr/bin/$pkg"
programs=("$exe" "$pkg")
[[ "$("$work/pkg/usr/bin/$exe" --version)" == "$pkg $version" ]]
# Weak symbols are optional: the program works without them.
glibc=$(objdump -T "$work/pkg/usr/bin/$exe" | awk '$2 != "w"' | grep -oE 'GLIBC_[0-9.]+' | cut -d_ -f2 | sort -uV | tail -1)
depends="libc6 (>= $glibc), libgcc-s1, ca-certificates$extra"
printf 'Vpn4Hound %s\nhttps://github.com/jorgelsc-dev/vpn4hound\nLicense: MIT\n' "$version" > "$work/pkg/usr/share/doc/$pkg/copyright"
install -d "$work/pkg/usr/lib/systemd/system"
install -m0644 "$here/$component"/*.service "$work/pkg/usr/lib/systemd/system/"
if [[ "$component" == server ]]; then
  install -Dm0644 "$work/server/assets/icon.svg" "$work/pkg/usr/share/icons/hicolor/scalable/apps/$pkg.svg"
  install -Dm0755 "$here/desktop-launch" "$work/pkg/opt/$pkg/desktop-launch"
  install -Dm0644 "$here/$pkg.desktop" "$work/pkg/usr/share/applications/$pkg.desktop"
fi

install -m0755 "$here/$component"/{postinst,prerm,postrm} "$work/pkg/DEBIAN/"
cat > "$work/pkg/DEBIAN/control" <<EOF
Package: $pkg
Version: $version
Architecture: $arch
Maintainer: jorgelsc-dev <62909911+jorgelsc-dev@users.noreply.github.com>
Section: net
Priority: optional
Depends: $depends
Recommends: $recommends
Installed-Size: $(du -sk "$work/pkg" | cut -f1)
Homepage: https://github.com/jorgelsc-dev/vpn4hound
Description: $summary
$details
EOF
dpkg-deb --root-owner-group --build "$work/pkg" "$out/${pkg}_${version}_${arch}.deb" >/dev/null
tar -C "$work/pkg/usr/bin" --owner=0 --group=0 -czf "$out/${pkg}_${version}_linux_${arch}.tar.gz" "${programs[@]}"
echo "$out/${pkg}_${version}_${arch}.deb"
