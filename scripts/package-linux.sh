#!/usr/bin/env bash
# Builds the Linux release: a tarball with both binaries, the desktop entry
# and the icon, and a .deb with the same files under /usr.
#
#   scripts/package-linux.sh                -> dist/cleaner-<v>-linux-<machine>.tar.gz, dist/cleaner_<v>_<arch>.deb, Formula/cleaner.rb
#   scripts/package-linux.sh install ~/.local -> the same files under ~/.local, launcher included
#
# The .deb maintainer comes from MAINTAINER, else from git config.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIST="$ROOT/dist"
LINUX="$ROOT/packaging/linux"
APP_ID="com.dreygur.cleaner"
BINARIES=(cleaner cleaner-ui)
ICON_SIZE="512x512"
# Loaded at run time, so dpkg-shlibdeps cannot see them: Vulkan, with EGL
# as the fallback renderer, and the Wayland client library.
RUNTIME_DEPS="libvulkan1, libegl1, libwayland-client0"

die() {
  echo "[-] $*" >&2
  exit 1
}

version() {
  awk -F'"' '/^version *=/ {print $2; exit}' "$ROOT/Cargo.toml"
}

build() {
  echo "[*] building $(uname -m)"
  cargo build --release --workspace --manifest-path "$ROOT/Cargo.toml"
}

# Lays out bin/ and share/ under prefix. exec is what the launcher runs.
stage() {
  local prefix="$1" exec="$2" b
  mkdir -p "$prefix/bin" "$prefix/share/applications" "$prefix/share/icons/hicolor/$ICON_SIZE/apps"
  for b in "${BINARIES[@]}"; do
    install -m 0755 "$ROOT/target/release/$b" "$prefix/bin/$b"
  done
  sed "s|@EXEC@|$exec|g" "$LINUX/$APP_ID.desktop.in" >"$prefix/share/applications/$APP_ID.desktop"
  install -m 0644 "$LINUX/$APP_ID.png" "$prefix/share/icons/hicolor/$ICON_SIZE/apps/$APP_ID.png"
}

# Package trees get the usual 0755 dirs and 0644 files whatever the umask.
# Never run on an install prefix, which holds files that are not ours.
normalize() {
  chmod -R u=rwX,go=rX "$1"
}

tarball() {
  local v="$1" name
  name="cleaner-$v-linux-$(uname -m)"
  rm -rf "${DIST:?}/$name"
  stage "$DIST/$name" "cleaner-ui"
  normalize "$DIST/$name"
  tar -C "$DIST" -czf "$DIST/$name.tar.gz" "$name"
  rm -rf "${DIST:?}/$name"
  echo "[+] $DIST/$name.tar.gz"
}

# Homebrew on Linux takes formulae only, so the tarball gets one beside
# the macOS cask.
formula() {
  local v="$1" sum
  sum="$(sha256sum "$DIST/cleaner-$v-linux-$(uname -m).tar.gz" | awk '{print $1}')"
  mkdir -p "$ROOT/Formula"
  sed -e "s/@VERSION@/$v/g" -e "s/@SHA256@/$sum/g" "$ROOT/packaging/cleaner-formula.rb.in" >"$ROOT/Formula/cleaner.rb"
  echo "[+] $ROOT/Formula/cleaner.rb (sha256 $sum), commit it with the release"
}

maintainer() {
  if [[ -n "${MAINTAINER:-}" ]]; then
    echo "$MAINTAINER"
    return
  fi
  local name email
  name="$(git -C "$ROOT" config user.name)" || die "set MAINTAINER or git user.name"
  email="$(git -C "$ROOT" config user.email)" || die "set MAINTAINER or git user.email"
  echo "$name <$email>"
}

# Shared library packages the binaries link against.
linked_deps() {
  local work="$1" b
  mkdir -p "$work/debian"
  echo "Source: cleaner" >"$work/debian/control"
  local args=()
  for b in "${BINARIES[@]}"; do
    args+=("$ROOT/target/release/$b")
  done
  (cd "$work" && dpkg-shlibdeps -O "${args[@]}" 2>/dev/null) | sed -n 's/^shlibs:Depends=//p'
}

deb() {
  local v="$1" arch work pkg out deps
  command -v dpkg-deb >/dev/null || die "dpkg-deb not found (apt install dpkg-dev)"
  command -v dpkg-shlibdeps >/dev/null || die "dpkg-shlibdeps not found (apt install dpkg-dev)"
  arch="$(dpkg --print-architecture)"
  work="$(mktemp -d)"
  # Clears itself, or it fires again when main returns and work is unset.
  trap 'rm -rf "$work"; trap - RETURN' RETURN
  pkg="$work/pkg"

  stage "$pkg/usr" "cleaner-ui"
  deps="$(linked_deps "$work")"
  [[ -n "$deps" ]] || die "dpkg-shlibdeps found no dependencies"
  mkdir -p "$pkg/DEBIAN"
  sed -e "s|@VERSION@|$v|" -e "s|@ARCH@|$arch|" \
    -e "s|@MAINTAINER@|$(maintainer)|" -e "s|@DEPENDS@|$deps, $RUNTIME_DEPS|" \
    "$LINUX/control.in" >"$pkg/DEBIAN/control"
  normalize "$pkg"

  out="$DIST/cleaner_${v}_${arch}.deb"
  dpkg-deb --root-owner-group --build "$pkg" "$out" >/dev/null
  echo "[+] $out"
}

# The launcher gets an absolute path, since a desktop session's PATH often
# leaves out ~/.local/bin.
install_to() {
  local prefix="$1"
  build
  stage "$prefix" "$prefix/bin/cleaner-ui"
  if command -v update-desktop-database >/dev/null; then
    update-desktop-database "$prefix/share/applications" ||
      echo "[!] update-desktop-database failed, the launcher shows after next login" >&2
  fi
  echo "[+] installed under $prefix"
}

main() {
  if [[ "${1:-}" == "install" ]]; then
    [[ -n "${2:-}" ]] || die "usage: $0 install PREFIX"
    install_to "$2"
    return
  fi
  local v
  v="$(version)"
  [[ -n "$v" ]] || die "no version in Cargo.toml"
  mkdir -p "$DIST"
  build
  tarball "$v"
  formula "$v"
  deb "$v"
}

main "$@"
