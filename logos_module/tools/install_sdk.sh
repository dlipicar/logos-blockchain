#!/usr/bin/env bash
# Installs the SDK, the nimble package `logos_sdk`, into logos_module/nimbledeps
# and sets up nimble.paths, as logos-core-nim's module-kit guide §9 says
# (sdk/docs/MODULE-KIT.md; DECISIONS G434, G436). Step N-3.4 [IMPL].
#
#   tools/install_sdk.sh CORE_CHECKOUT
#
# Until the repository split's extraction the SDK has no address of its own, so
# the module requires it by name and has no nimble.lock yet (README, "Building").
#
# - The SDK is installed from a copy of CORE_CHECKOUT's HEAD commit with no
#   `origin`, which this script makes in a temporary directory. From a checkout
#   with an origin, Nimble records the repository's root, and from a working
#   tree it installs uncommitted files under the HEAD's revision.
# - One SDK revision per Nimble directory: an existing nimbledeps/ is refused.
#   Remove it (and nimble.paths) first.
# - The SDK's dependencies and the module's are the same six packages. They are
#   copied from CORE_CHECKOUT's own installs, the directories its nimble.lock
#   names, so nothing is fetched and the versions are core's locked ones.
# - Nimble runs offline, with --useSystemNim, under a fresh HOME, XDG_CONFIG_HOME
#   and XDG_CACHE_HOME outside every checkout (G436). Its package list is copied
#   from CORE_CHECKOUT's Nimble directory too: without one, Nimble 0.26.2 asks to
#   download it even offline, and -y says yes.
# - The core commit goes to nimbledeps/logos_sdk.core-commit. test_units checks
#   that one SDK is installed, that nimble.paths names it, that lcn-gen comes
#   from it, and that the commit is LCN_CORE's when LCN_CORE is set.
set -euo pipefail

if [ $# -ne 1 ]; then
  echo "usage: tools/install_sdk.sh CORE_CHECKOUT" >&2
  exit 64
fi
core=$(cd "$1" && pwd)
module=$(cd "$(dirname "$0")/.." && pwd)
deps=$module/nimbledeps

if [ -e "$deps" ] || [ -e "$module/nimble.paths" ]; then
  echo "install_sdk: $deps or nimble.paths exists; remove both first (one SDK revision per Nimble directory)" >&2
  exit 1
fi
command -v nimble >/dev/null || { echo "install_sdk: no nimble on PATH" >&2; exit 1; }
case "$(nimble --version 2>/dev/null | head -1)" in
  *" v0.2"[6-9]*|*" v0."[3-9]*) ;;
  *) echo "install_sdk: Nimble >= 0.26 is needed (G436)" >&2; exit 1 ;;
esac
commit=$(git -C "$core" rev-parse --verify HEAD)

work=$(mktemp -d "${TMPDIR:-/tmp}/lbm-sdk.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/home/.config" "$work/home/.cache"
export HOME=$work/home XDG_CONFIG_HOME=$work/home/.config XDG_CACHE_HOME=$work/home/.cache

# The copy, with no origin, at the commit.
git clone -q --no-checkout "$core" "$work/copy"
git -C "$work/copy" remote remove origin
git -C "$work/copy" checkout -q --detach "$commit"

# The six packages, from core's installs as its lock names them.
mkdir -p "$deps/pkgs2"
for name in results chronos stew bearssl httputils unittest2; do
  dir=$(cd "$core" && nim --hints:off --eval:"
import std/json
let lock = parseJson(readFile(\"nimble.lock\"))
let p = lock[\"packages\"][\"$name\"]
echo \"$name-\" & p[\"version\"].getStr & \"-\" & p[\"checksums\"][\"sha1\"].getStr")
  src=$core/nimbledeps/pkgs2/$dir
  [ -d "$src" ] || { echo "install_sdk: $src is missing (run core's nimble setup -l)" >&2; exit 1; }
  cp -R "$src" "$deps/pkgs2/"
done
for f in packages_official.json packages_temp.json; do
  [ -f "$core/nimbledeps/$f" ] || { echo "install_sdk: $core/nimbledeps/$f is missing" >&2; exit 1; }
  cp "$core/nimbledeps/$f" "$deps/"
done

( cd "$work/copy/sdk" && nimble --useSystemNim -y --offline --nimbleDir:"$deps" install )
( cd "$module" && nimble --useSystemNim -y --offline -l setup )
echo "$commit" > "$deps/logos_sdk.core-commit"
echo "install_sdk: logos_sdk from core $commit"
