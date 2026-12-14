#!/usr/bin/env bash
# Builds vpn4hound-server or vpn4hound-cli as a .deb from the committed tree (git HEAD).
# Usage: packaging/build_deb.sh server|cli VERSION OUTDIR
#
# The package carries wheels for CPython 3.12-3.14 (x86_64): the distributions' own
# python3-cryptography lacks ML-KEM (needs cryptography>=47). postinst builds a private venv
# with the system python3 from those wheels only (no network) under /opt/<package>/venv-VERSION.
set -euo pipefail
component=${1:?server|cli} version=${2:?version} out=${3:?outdir}
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "bad version: $version" >&2; exit 1; }
root=$(git rev-parse --show-toplevel)
here="$root/packaging"
case "$component" in
  server) pkg=vpn4hound-server dist=vpn4hound exe=Vpn4HoundServer
          depends="python3 (>= 3.12), python3-venv, iproute2, iptables"
          recommends="sudo"
          summary="Vpn4Hound VPN server, traffic inspection and web control panel"
          details=" Isolated post-quantum (X25519 + ML-KEM-768) UDP VPN server with capture,
 inspection and a loopback web control panel. Run Vpn4HoundServer (or the
 desktop launcher): it asks for sudo and prints the panel URL." ;;
  cli)    pkg=vpn4hound-cli dist=vpn4hound-cli exe=Vpn4HoundCli
          depends="python3 (>= 3.12), python3-venv, iproute2"
          recommends="sudo, systemd-resolved"
          summary="Vpn4Hound full-tunnel VPN client"
          details=" Linux client for the Vpn4Hound server: post-quantum (X25519 + ML-KEM-768)
 handshake, full IPv4 tunnel with temporary policy routing, optional SOCKS mode." ;;
  *) echo "unknown component: $component" >&2; exit 1 ;;
esac

work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
mkdir -p "$out"; out=$(cd "$out" && pwd)
git -C "$root" archive HEAD "$component" | tar -x -C "$work"
sed -i -E "0,/^version = \".*\"/s//version = \"$version\"/" "$work/$component/pyproject.toml"
grep -q "^version = \"$version\"" "$work/$component/pyproject.toml"

wheels="$work/pkg/opt/$pkg/wheels"
mkdir -p "$wheels"
python3 -m pip wheel --quiet --no-deps --wheel-dir "$wheels" "$work/$component"
project_wheel=$(ls "$wheels"/*.whl)
for py in 3.12 3.13 3.14; do
  python3 -m pip download --quiet --only-binary=:all: --implementation cp --python-version "$py" \
    --platform manylinux_2_34_x86_64 --platform manylinux_2_28_x86_64 --platform manylinux_2_17_x86_64 \
    --platform manylinux2014_x86_64 --platform any --dest "$wheels" "$project_wheel"
done

mkdir -p "$work/pkg/usr/bin" "$work/pkg/DEBIAN" "$work/pkg/usr/share/doc/$pkg"
ln -s "/opt/$pkg/venv/bin/$exe" "$work/pkg/usr/bin/$exe"
printf 'Vpn4Hound %s\nhttps://github.com/jorgelsc-dev/Vpn4Hound\nLicense: MIT\n' "$version" > "$work/pkg/usr/share/doc/$pkg/copyright"
if [[ "$component" == server ]]; then
  install -Dm0644 "$work/server/vpn4hound/web/assets/icon.svg" "$work/pkg/usr/share/icons/hicolor/scalable/apps/$pkg.svg"
  install -Dm0755 "$here/desktop-launch" "$work/pkg/opt/$pkg/desktop-launch"
  install -Dm0644 "$here/$pkg.desktop" "$work/pkg/usr/share/applications/$pkg.desktop"
fi

for script in postinst postrm; do
  sed -e "s/@PKG@/$pkg/g" -e "s/@DIST@/$dist/g" -e "s/@VERSION@/$version/g" "$here/$script" > "$work/pkg/DEBIAN/$script"
  chmod 0755 "$work/pkg/DEBIAN/$script"
done
cat > "$work/pkg/DEBIAN/control" <<EOF
Package: $pkg
Version: $version
Architecture: amd64
Maintainer: jorgelsc-dev <62909911+jorgelsc-dev@users.noreply.github.com>
Section: net
Priority: optional
Depends: $depends
Recommends: $recommends
Installed-Size: $(du -sk "$work/pkg" | cut -f1)
Homepage: https://github.com/jorgelsc-dev/Vpn4Hound
Description: $summary
$details
EOF
dpkg-deb --root-owner-group --build "$work/pkg" "$out/${pkg}_${version}_amd64.deb" >/dev/null
echo "$out/${pkg}_${version}_amd64.deb"
