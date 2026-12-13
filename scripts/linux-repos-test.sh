#!/usr/bin/env bash
# Install Akev from repositories built by scripts/linux-repos.sh, with the commands users are
# given (docs/RELEASING.md), in clean containers: Ubuntu 22.04 and Debian 13 with apt, Fedora
# with dnf (gpgcheck and repo_gpgcheck on). Checks that the newest version is the one installed.
#
#   scripts/linux-repos-test.sh <site-dir> <expected-version> [<expected-rpm-version>]
#
# Serves <site-dir> on 127.0.0.1 (PORT, default 18765) in place of packages.akev.dev. Uses
# docker; CONTAINER=podman for podman. Only amd64 packages are tested.
set -euo pipefail
site=${1:?usage: scripts/linux-repos-test.sh <site-dir> <expected-version> [<expected-rpm-version>]}
version=${2:?expected version}
rpm_version=${3:-$version}
engine=${CONTAINER:-docker}
port=${PORT:-18765}
base=http://127.0.0.1:$port

python3 -m http.server --bind 127.0.0.1 --directory "$site" "$port" >/dev/null 2>&1 &
server=$!
trap 'kill $server' EXIT
for _ in $(seq 50); do curl -fsS -o /dev/null "$base/akev.asc" 2>/dev/null && break; sleep 0.2; done

# Tauri turns a pre-release suffix into ~ for rpm (and deb sorts ~ the same way). Runs in
# the container, so it stays unexpanded here.
# shellcheck disable=SC2016
check='case "$1" in "$VERSION"|"${VERSION//-/\~}") echo "$2: akev $1 installed" ;; *) echo "$2: installed akev $1, expected $VERSION" >&2; exit 1 ;; esac'

apt_test() { # image
  "$engine" run --rm --network host -e BASE="$base" -e VERSION="$version" -e CHECK="$check" "$1" bash -euc '
    export DEBIAN_FRONTEND=noninteractive
    apt-get -qq update && apt-get -qq install -y curl ca-certificates >/dev/null 2>&1
    curl -fsSL "$BASE/akev.gpg" -o /usr/share/keyrings/akev.gpg
    echo "deb [signed-by=/usr/share/keyrings/akev.gpg] $BASE/apt stable main" > /etc/apt/sources.list.d/akev.list
    apt-get -qq update
    apt-get -qq install -y akev >/tmp/install.log 2>&1 || { tail -40 /tmp/install.log; exit 1; }
    bash -c "$CHECK" _ "$(dpkg-query -W -f "\${Version}" akev)" "'"$1"'"'
}

dnf_test() { # image
  "$engine" run --rm --network host -e BASE="$base" -e VERSION="$rpm_version" -e CHECK="$check" "$1" bash -euc '
    curl -fsSL "$BASE/rpm/akev.repo" | sed "s|https://packages.akev.dev|$BASE|g" > /etc/yum.repos.d/akev.repo
    grep -qx "gpgcheck=1" /etc/yum.repos.d/akev.repo
    dnf -y install akev >/tmp/install.log 2>&1 || { tail -40 /tmp/install.log; exit 1; }
    bash -c "$CHECK" _ "$(rpm -q --qf "%{VERSION}" akev)" "'"$1"'"'
}

shopt -s nullglob
debs=("$site"/apt/pool/main/*_amd64.deb)
rpms=("$site"/rpm/*.x86_64.rpm)
if [ ${#debs[@]} -gt 0 ]; then
  apt_test docker.io/library/ubuntu:22.04
  apt_test docker.io/library/debian:trixie
else
  echo "no amd64 .deb in $site: apt not tested" >&2
fi
if [ ${#rpms[@]} -gt 0 ]; then
  dnf_test docker.io/library/fedora:latest
else
  echo "no x86_64 .rpm in $site: dnf not tested" >&2
fi
