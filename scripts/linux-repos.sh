#!/usr/bin/env bash
# Build the signed apt and dnf repositories served at https://packages.akev.dev from a folder
# of .deb and .rpm files (any number of versions; publish.yml passes the last few releases):
#
#   scripts/linux-repos.sh <dist-dir> <out-dir> <gpg-key-fingerprint>
#
# <out-dir> must not exist yet: the repositories are rebuilt from scratch every time. The key
# must be in gpg's keyring; with GPG_PASSPHRASE set it is unlocked with that, otherwise
# gpg-agent asks. Needs dpkg-dev (dpkg-scanpackages), apt-utils (apt-ftparchive),
# createrepo_c and gpg. The .rpm files should already be signed with the same key (the
# release workflow signs them): akev.repo turns on gpgcheck.
#
# Layout: akev.gpg / akev.asc (public key), apt/ (suite "stable", component "main", amd64 and
# arm64) and rpm/ (with akev.repo). User instructions: docs/RELEASING.md.
set -euo pipefail
dist=${1:?usage: scripts/linux-repos.sh <dist-dir> <out-dir> <gpg-key-fingerprint>}
out=${2:?out dir}
key=${3:?gpg key fingerprint}
[ -e "$out" ] && { echo "$out already exists" >&2; exit 1; }

sign() {
  if [ -n "${GPG_PASSPHRASE:-}" ]; then
    gpg --batch --yes --pinentry-mode loopback --passphrase-fd 3 --local-user "$key" "$@" 3<<<"$GPG_PASSPHRASE"
  else
    gpg --batch --yes --local-user "$key" "$@"
  fi
}

shopt -s nullglob
debs=("$dist"/*.deb)
rpms=("$dist"/*.rpm)
[ ${#debs[@]} -gt 0 ] || [ ${#rpms[@]} -gt 0 ] || { echo "no .deb or .rpm files in $dist" >&2; exit 1; }

mkdir -p "$out/apt/pool/main" "$out/rpm"
gpg --export "$key" > "$out/akev.gpg"
gpg --armor --export "$key" > "$out/akev.asc"

# apt: one "stable" suite, component "main", amd64 and arm64.
[ ${#debs[@]} -eq 0 ] || cp "${debs[@]}" "$out/apt/pool/main/"
for arch in amd64 arm64; do
  dir="$out/apt/dists/stable/main/binary-$arch"
  mkdir -p "$dir"
  (cd "$out/apt" && dpkg-scanpackages --multiversion --arch "$arch" pool/main /dev/null) > "$dir/Packages"
  gzip -9kf "$dir/Packages"
done
# Written next to the suite and moved in: apt-ftparchive would otherwise list the half-written
# Release file in itself.
(cd "$out/apt/dists/stable" && apt-ftparchive \
  -o APT::FTPArchive::Release::MD5=false \
  -o APT::FTPArchive::Release::SHA1=false \
  -o APT::FTPArchive::Release::Origin=Akev \
  -o APT::FTPArchive::Release::Label=Akev \
  -o APT::FTPArchive::Release::Suite=stable \
  -o APT::FTPArchive::Release::Codename=stable \
  -o APT::FTPArchive::Release::Architectures="amd64 arm64" \
  -o APT::FTPArchive::Release::Components=main \
  release . > ../Release.new)
mv "$out/apt/dists/Release.new" "$out/apt/dists/stable/Release"
sign --armor --detach-sign -o "$out/apt/dists/stable/Release.gpg" "$out/apt/dists/stable/Release"
sign --clearsign -o "$out/apt/dists/stable/InRelease" "$out/apt/dists/stable/Release"

# dnf: each package is signed (gpgcheck) and so is the metadata (repo_gpgcheck).
[ ${#rpms[@]} -eq 0 ] || cp "${rpms[@]}" "$out/rpm/"
createrepo_c --quiet "$out/rpm"
sign --armor --detach-sign -o "$out/rpm/repodata/repomd.xml.asc" "$out/rpm/repodata/repomd.xml"
cat > "$out/rpm/akev.repo" <<REPO
[akev]
name=Akev
baseurl=https://packages.akev.dev/rpm
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=https://packages.akev.dev/akev.asc
REPO
echo "Repositories written to $out"
