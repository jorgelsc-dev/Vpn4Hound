#!/usr/bin/env bash
# Builds the signed APT repository published on GitHub Pages.
# Usage: packaging/build_apt_repo.sh DEBS_DIR OUT_DIR KEY_FINGERPRINT   (the key must be in gpg's keyring)
# Layout: OUT/apt/{pool/main/*.deb, dists/stable/{InRelease,Release,Release.gpg,main/binary-{amd64,arm64}/Packages*}},
#         OUT/vpn4hound-archive-keyring.{gpg,asc}, OUT/install{,-server,-cli}.sh, OUT/index.html
set -euo pipefail
debs=$(cd "${1:?debs dir}" && pwd); out=${2:?out dir}; key=${3:?key fingerprint}
here=$(cd "$(dirname "$0")" && pwd)
rm -rf "$out"; mkdir -p "$out/apt/pool/main" "$out"/apt/dists/stable/main/binary-{amd64,arm64}
out=$(cd "$out" && pwd)
cp "$debs"/*.deb "$out/apt/pool/main/"
cd "$out/apt"
for arch in amd64 arm64; do
  apt-ftparchive --arch "$arch" packages pool/main > "dists/stable/main/binary-$arch/Packages"
  gzip -9kn "dists/stable/main/binary-$arch/Packages"
done
apt-ftparchive \
  -o APT::FTPArchive::Release::Origin=Vpn4Hound -o APT::FTPArchive::Release::Label=Vpn4Hound \
  -o APT::FTPArchive::Release::Suite=stable -o APT::FTPArchive::Release::Codename=stable \
  -o APT::FTPArchive::Release::Architectures="amd64 arm64" -o APT::FTPArchive::Release::Components=main \
  -o "APT::FTPArchive::Release::Description=Vpn4Hound server and client" \
  release dists/stable > "$out/Release.tmp"
mv "$out/Release.tmp" dists/stable/Release
gpg --batch --yes --local-user "$key" --digest-algo SHA512 --clearsign -o dists/stable/InRelease dists/stable/Release
gpg --batch --yes --local-user "$key" --digest-algo SHA512 -abs -o dists/stable/Release.gpg dists/stable/Release
gpg --export "$key" > "$out/vpn4hound-archive-keyring.gpg"
gpg --armor --export "$key" > "$out/vpn4hound-archive-keyring.asc"
install -m 0644 "$here/apt/install.sh" "$out/install.sh"
install -m 0644 "$here/../install-server.sh" "$here/../install-cli.sh" "$out/"
versions=$(cd pool/main && ls *.deb | sed -E 's/\.deb$//; s/_/ /g' | sort -k1,1 -k2,2V | awk '{print "<li><code>" $1 " " $2 " " $3 "</code></li>"}')
cat > "$out/index.html" <<HTML
<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>Vpn4Hound APT repository</title></head>
<body style="font-family:system-ui,sans-serif;max-width:760px;margin:40px auto;padding:0 16px">
<h1>Vpn4Hound APT repository</h1>
<p>The server and the client go on different machines; install only what each one needs.</p>
<h2>Server</h2><p>The machine that runs the VPN and the control panel:</p>
<pre>curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install-server.sh | sudo sh</pre>
<h2>Client</h2><p>Each machine that connects to the VPN:</p>
<pre>curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install-cli.sh | sudo sh</pre>
<p>Logged in as root on a machine without sudo: drop <code>sudo</code> (<code>... | sh</code>).</p>
<p>Updates on either machine arrive with <code>sudo apt update &amp;&amp; sudo apt upgrade</code>. Signing key fingerprint: <code>$key</code></p>
<h2>Packages</h2><ul>$versions</ul>
<p><a href="https://github.com/jorgelsc-dev/vpn4hound">Source and releases</a></p></body></html>
HTML
touch "$out/.nojekyll"
echo "$out"
