#!/usr/bin/env bash
# PINNED COPY (slice 37, 0.2.39): ports/tools/launcher-game.sh moved to pin
# 7ec3f5b on 2026-12-14 and refuses this port's 11cd443 package (exit 5,
# launcher-build-0.2.39.log). This copy changes only SDK_PIN/SDK_DL/ROOT to
# the 11cd443 values so the in-flight slice can build its game; invoke with
# HORIZON_SDK_PIN_SHORT=11cd443 and --pin-isolated.
# The SDK in-game leg: build a game that carries a port's flat `.hmod`, hand its
# paths to the port's `tools/e2e.sh`, and keep everything out of `/tmp`.
#
# Until 2026-11-18 no game binary existed at the campaign's SDK pin, so a port
# could not be run in game at all. Horizon's `nightly` release is now commit
# `0a875da` — the exact pin every port's `[native]` block declares — and the
# launcher (0.2.78) builds a game from the SDK with the mod compiled in:
#
#   launcher-game.sh ensure                       # install + verify the launcher
#   gh-slice.sh prepare (hosted) <mod> [--port DIR]     # pin instance, native-build, export
#   hosted workflow env (gh-slice.sh) <mod>                    # print the exports for e2e
#   gh-slice.sh (hosted) <mod> [--port DIR] [--rebuild] [--pin-isolated]
#                                                 # build (if needed) + leased e2e
#   launcher-game.sh reap <mod>                   # kill this mod's leftover game/ctl + socket
#   launcher-game.sh verify                       # re-check the install, no build
#   launcher-game.sh seed                         # seed the SDK index + local channel only
#
# The one-line recipe a port brief uses:
#
#   ports/tools/gh-slice.sh (hosted) <mod>
#
# or, with the two steps visible (the eval shape every brief can quote):
#
#   eval "$(ports/tools/hosted workflow env (gh-slice.sh) <mod>)"
#   ports/tools/build-slot.sh run --job e2e-<mod> --port ports/<mod> --step e2e -- \
#       bash ports/<mod>/tools/e2e.sh
#
# Why an *export* step: the launcher's version folder sits under
# `<data>/horizon-launcher/versions/`, and the game refuses to start there with
# exit 78 and "this managed installation has unregistered cache directories"
# unless the launcher's Play started it (Play wants a signed-in Microsoft
# account we do not have). Horizon's own `docs/modding` says a native build is
# distributed by moving "the executable, prepared resources and
# `horizon-native-mods/` package directory together" — that is what `build`
# does, by hard link (same filesystem, no extra bytes), into
# `~/.cache/horizon-e2e/<pin>/<mod>/`, where the game is a plain direct launch.
#
# Everything lives under `${HORIZON_E2E_ROOT:-~/.cache/horizon-e2e}`: `/tmp` is
# a 7.5 GB tmpfs that has been 100 % full, and a build there fails for the wrong
# reason. The script refuses a root under `/tmp` rather than discovering it late.
#
# How the instance is chosen, and why it must be pinned (2026-12-09, pin `11cd443`).
# `native-build [FOLDER]` builds the folder's project (the folder argument is
# honoured — the old report's "it builds the instance's installed mods instead"
# was wrong), but it starts the build from the version *the instance plays*
# (`base_for`: "a rebuild stays on the Horizon it plays"), and `fit::judge`
# compares the package's `[native] horizon` with that build's commit. Instance
# `e2e` played `native-0a875da-…`, so a pin-`11cd443` package is not `MadeFor`
# there and the build is refused before compiling (measured variants and texts:
# evidence/repin-11cd443-launcher). So `build` first keeps the instance on THIS
# script's pin: `launcher instance version <instance> <nightly at $SDK_PIN>`.
# That command is idempotent and skips the native-mod switch-off check when the
# version it names is the one played (Play sets `self.version` after that check),
# which is also the way out of a stale `native-*` instance. `build <mod>` gives
# `e2e` (or `HORIZON_E2E_INSTANCE`) the pin; `run <mod> --pin-isolated` gives the
# per-pin instance `<mod>-e2e-<pin7>` instead, so two pins never share one game.
#
# Where the SDK comes from. The launcher reads the pin's `sdk.json`, `SHA256SUMS(.sig)`
# and the prebuilt-game slices from `HORIZON_SDK_BASE` (default here:
# `https://dl.playhorizon.dev`, the campaign channel; its SHA256SUMS is Ed25519-signed
# and the launcher refuses anything that does not verify). Its own default base is
# GitHub's release downloads, where `sdk-11cd443…` is 404, so without this the pin
# answers "The mod tools for nightly-2026-12-06-11cd443 aren't ready yet" and nothing
# builds. Override with `HORIZON_SDK_BASE=<url-or-folder>`; the folder form must hold
# `sdk-<pin>/` with the same files (`/tmp` is fine for reading, not for the cache root).
set -uo pipefail

TOOLS=$(cd "$(dirname "$0")" && pwd)
ROOT=/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports          # <campaign>/ports (pinned copy: this file lives in the port's tools/)
CAMPAIGN=/home/adlf/Desktop/all_the_mods_10_rust_rewrite

# User-local ALSA/libudev dev prefix (remote box fix 2026-12-14: no sudo for
# -dev packages there; debs extracted to ~/local-dev with fixed .pc prefixes).
# Harmless where absent (local box uses system headers).
if [ -d "$HOME/local-dev/lib/x86_64-linux-gnu/pkgconfig" ]; then
    export PKG_CONFIG_PATH="$HOME/local-dev/lib/x86_64-linux-gnu/pkgconfig:$HOME/local-dev/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
    export LIBRARY_PATH="$HOME/local-dev/lib/x86_64-linux-gnu${LIBRARY_PATH:+:$LIBRARY_PATH}"
fi

LAUNCHER_VERSION=0.2.92
# The release's own `SHA256SUMS` entry for the Linux tarball, and the extracted
# program's hash. Both are checked before the binary is used.
LAUNCHER_TARBALL_SHA=def1febd8f1a30f108d81ae321b9b687d4971150489cc9b4ab8fff4317d8b145
LAUNCHER_BIN_SHA=659f8800b51a3560c36e359a762bf780b926f23ef90fa5b7359f744c876df0f0
RELEASE_BASE=https://github.com/horizon-rust/horizon/releases/download/launcher%40$LAUNCHER_VERSION
LAUNCHER_DIR=$ROOT/_shared/bin/launcher-$LAUNCHER_VERSION

# The campaign's SDK pin (ARCHITECTURE.md §5). A package whose `[native]` names
# another commit is refused: the launcher's Nightly and the package must agree,
# and a wrapper that silently built across a pin mismatch would report an e2e
# about code nobody ships.
# Campaign pin adopted 2026-12-14 (ARCHITECTURE.md §5, var/migration/repin-7ec3f5b.md);
# the previous pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` is retired history.
SDK_PIN=11cd4438f756aa5ed1fb90802dfde0cf7a9e38be
MIXINS_PIN=e59da9094f0c2fdda6c627fe9eff22dec6a906f0
PIN=${HORIZON_SDK_PIN_SHORT:-${SDK_PIN:0:7}}      # `0a875da`, the campaign's name

E2E_ROOT=${HORIZON_E2E_ROOT:-$HOME/.cache/horizon-e2e}
DATA=$E2E_ROOT/root/data
CONFIG=$E2E_ROOT/root/config
HOME_DIR=$E2E_ROOT/root/home
VERSIONS=$DATA/horizon-launcher/versions
INSTANCE=${HORIZON_E2E_INSTANCE:-e2e}
RES_VERSION=26.3

# Where the launcher reads `<tag>/sdk.json`, `SHA256SUMS`, `.sig` and the prebuilt-game
# slices it compiles mods with (env `HORIZON_SDK_BASE` in the launcher's own words: an
# `http(s)` URL without a trailing `/`, or a folder). The launcher's built-in base is
# `https://github.com/horizon-rust/horizon/releases/download`, where `sdk-11cd443…` 404s
# (repin-11cd443-launcher evidence) — so a pin package there answers "The mod tools for
# nightly-2026-12-06-11cd443 aren't ready yet" and no game is built. A *local* signed
# channel folder (materialised by `seed_sdk` below) is what this script uses; its
# `SHA256SUMS` is checked by the launcher against `horizon-release-sign`'s keys, so a
# foreign or edited slice is refused. Override with `HORIZON_SDK_BASE`.
SDK_LOCAL=$ROOT/_shared/sdk
SDK_DIR=$SDK_LOCAL/${HORIZON_SDK_PIN_SHORT:-7ec3f5b}
SDK_CHANNEL=${HORIZON_SDK_BASE:-$SDK_DIR/channel}
# The campaign's own download cache for the pin's release files (`sdk-7ec3f5b…`
# = 16 assets + sdk.json; hard-linked from `ports/_shared/sdk/7ec3f5b/channel/`).
# It may be deleted; `seed_sdk` keeps a re-fetch fallback. (History: the previous
# pin's cache was `var/migration/repin-exec/dl`, `nightly-2026-12-06-11cd443`.)
SDK_DL=${HORIZON_SDK_DL:-$CAMPAIGN/var/migration/repin-exec/dl}
SDK_URL=${HORIZON_SDK_URL:-https://dl.playhorizon.dev/sdk-$SDK_PIN}
SDK_CACHE=$DATA/horizon-launcher/native/sdk


say() { printf '%s: %s\n' "${0##*/}" "$*" >&2; }
die() { printf '%s: %s\n' "${0##*/}" "$*" >&2; exit "${2:-1}"; }

# The launcher is a desktop app, but every leg below is a CLI subcommand: no
# window, no display, no account. Its data folder is ours, so the campaign's
# cache root holds the whole installation.
launcher() {
    env XDG_DATA_HOME="$DATA" XDG_CONFIG_HOME="$CONFIG" HOME="$HOME_DIR" \
        HORIZON_SDK_BASE="$SDK_CHANNEL" \
        "$LAUNCHER_DIR/horizon-launcher" "$@"
}

require_root() {
    case "$E2E_ROOT" in
        /tmp/*|/tmp) die "HORIZON_E2E_ROOT=$E2E_ROOT is under /tmp (a 7.5 GB tmpfs that has been full); use a folder on /home" 2 ;;
    esac
    mkdir -p "$DATA" "$CONFIG" "$HOME_DIR" "$E2E_ROOT/scratch" || die "cannot create $E2E_ROOT" 3
}

# The Ed25519 key Horizon signs releases with, read from a checkout rather than
# copied: `crates/horizon-release-sign/release-keys.txt` is the file the launcher
# and `horizon-server update` build in, and a comment in it forbids editing.
release_keys() {
    local f
    for f in "$CAMPAIGN/horizon/crates/horizon-release-sign/release-keys.txt" \
             "$ROOT"/_shared/pins/horizon-*/crates/horizon-release-sign/release-keys.txt; do
        [ -f "$f" ] && { echo "$f"; return 0; }
    done
    return 1
}

# Verify `SHA256SUMS` (tag launcher@<version>) and the tarball against it.
verify_release() {
    local dir=$1 keys sig py
    keys=$(release_keys) || { say "no release-keys.txt in the tree: checksum only"; keys=""; }
    if [ -n "$keys" ] && command -v python3 >/dev/null 2>&1; then
        if py=$(python3 - "$dir" "$keys" "launcher@$LAUNCHER_VERSION" <<'PY'
import base64, sys
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
folder, keys_file, tag = sys.argv[1:]
pubs = [l.strip() for l in open(keys_file) if l.strip() and not l.startswith("#")]
sig = base64.b64decode(open(folder + "/SHA256SUMS.sig", "rb").read().strip())
sums = open(folder + "/SHA256SUMS", "rb").read()
message = f"horizon release {tag}\n".encode() + sums
for line in pubs:
    key = Ed25519PublicKey.from_public_bytes(base64.b64decode(line))
    try:
        key.verify(sig, message)
        print("signature-ok")
        break
    except Exception:
        continue
else:
    print("signature-mismatch")
PY
        ); then
            [ "$py" = signature-ok ] || die "$dir/SHA256SUMS is not signed for launcher@$LAUNCHER_VERSION by any key in $keys" 4
        else
            say "signature check skipped (python cryptography missing): checksum only"
        fi
    else
        say "signature check skipped (no key file or python): checksum only"
    fi
}

ensure() {
    require_root
    mkdir -p "$LAUNCHER_DIR"
    local bin=$LAUNCHER_DIR/horizon-launcher
    if [ -x "$bin" ] && [ "$(sha256sum "$bin" | cut -d' ' -f1)" = "$LAUNCHER_BIN_SHA" ]; then
        return 0
    fi
    say "installing horizon-launcher $LAUNCHER_VERSION into $LAUNCHER_DIR"
    local tarball=$LAUNCHER_DIR/horizon-launcher-linux-x86_64.tar.gz
    local rc=0
    curl -fsSL -m 600 -o "$tarball" "$RELEASE_BASE/horizon-launcher-linux-x86_64.tar.gz" || rc=1
    curl -fsSL -m 120 -o "$LAUNCHER_DIR/SHA256SUMS" "$RELEASE_BASE/SHA256SUMS" || rc=1
    curl -fsSL -m 120 -o "$LAUNCHER_DIR/SHA256SUMS.sig" "$RELEASE_BASE/SHA256SUMS.sig" || rc=1
    [ "$rc" = 0 ] || die "download from $RELEASE_BASE failed" 6
    local want got
    want=$(awk '$2 == "horizon-launcher-linux-x86_64.tar.gz" { print $1 }' "$LAUNCHER_DIR/SHA256SUMS")
    got=$(sha256sum "$tarball" | cut -d' ' -f1)
    [ "$want" = "$got" ] || die "tarball sha256 $got != $want from the release's SHA256SUMS" 4
    [ "$got" = "$LAUNCHER_TARBALL_SHA" ] || say "note: tarball sha256 is $got, recorded $LAUNCHER_TARBALL_SHA"
    verify_release "$LAUNCHER_DIR"
    tar xzf "$tarball" -C "$LAUNCHER_DIR" || die "cannot extract $tarball" 6
    [ "$(sha256sum "$bin" | cut -d' ' -f1)" = "$LAUNCHER_BIN_SHA" ] \
        || die "extracted horizon-launcher does not match $LAUNCHER_BIN_SHA" 4
    local version
    version=$("$bin" --version 2>&1) || die "$bin --version failed" 4
    say "$version installed (sha256 ${LAUNCHER_BIN_SHA:0:12}…)"
}

# The installed Nightly whose tag names this campaign's pin, e.g.
# `nightly-2026-11-20-0a875da`. Installs it when it is missing; a Nightly that
# has moved past the pin is a refusal, not a quiet rebuild against other code.
nightly_tag() {
    local tag
    tag=$(launcher versions --installed --json 2>/dev/null \
        | python3 -c 'import json,sys
try: d=json.load(sys.stdin)
except Exception: d={}
print(next((v for v in d.get("installed",[]) if v.endswith("-'$PIN'")), ""))')
    if [ -z "$tag" ]; then
        if [ -n "$(launcher versions --installed --json 2>/dev/null | grep -o 'nightly-[0-9-]*-[0-9a-f]*' | head -1)" ]; then
            die "the installed Nightly is not $PIN: $(launcher versions --installed --json | tr -d '\n') — the launcher has moved past the campaign pin (refusing to build across it)" 5
        fi
        say "installing the Nightly at $PIN (one download, ~74 MB)"
        launcher install nightly --json >&2 || die "horizon-launcher install nightly failed" 6
        tag=$(launcher versions --installed --json 2>/dev/null \
            | python3 -c 'import json,sys
print(next((v for v in json.load(sys.stdin).get("installed",[]) if v.endswith("-'$PIN'")), ""))')
        [ -n "$tag" ] || die "the Nightly release is no longer $PIN: $(launcher versions --installed --json | tr -d '\n')" 5
    fi
    echo "$tag"
}

prepared() { [ -f "$VERSIONS/$1/.local/horizon-client/$RES_VERSION/horizon-resources.json" ]; }

# `native/sdk/<commit>/sdk.json` is the launcher's "this build has mod tools" marker: the
# kept copy is read *before* any release lookup (`sdk_cache::index_in`, `let kept = …`).
# Write the pin's index there from the campaign's verified mirror (bytes compared, never
# overwritten with different bytes), and record `native/sdk/versions/<tag>` = the commit,
# which `build_of_in` reads first. Both are idempotent.
seed_index() { # tag
    local tag=$1 cache=$SDK_CACHE/$SDK_PIN src=$SDK_DIR keep=$SDK_CACHE/versions/$1 have
    mkdir -p "$cache" "$SDK_CACHE/versions" || die "cannot create $cache" 3
    [ "$(cat "$SDK_DIR/sdk.json" 2>/dev/null | sha256sum | cut -d' ' -f1)" = \
      "$(cat "$src/sdk.json" 2>/dev/null | sha256sum | cut -d' ' -f1)" ] \
        || die "the SDK mirror $SDK_DIR is missing sdk.json (or is another pin's)" 5
    if [ -e "$cache/sdk.json" ] && ! cmp -s "$SDK_DIR/sdk.json" "$cache/sdk.json"; then
        die "$cache/sdk.json already holds a different index than $SDK_DIR/sdk.json; refusing to overwrite it —
delete $cache (the launcher rebuilds its own copy) and run again" 5
    fi
    for f in sdk.json surface.json; do
        [ -f "$cache/$f" ] || cp -p "$SDK_DIR/$f" "$cache/$f" || die "cannot seed $cache/$f" 5
    done
    have=$(cat "$keep" 2>/dev/null || true)
    if [ "$have" != "$SDK_PIN" ]; then
        printf '%s\n' "$SDK_PIN" > "$keep" || die "cannot record $keep" 5
    fi
    say "seeded the launcher's SDK index: $cache (sdk.json, surface.json) and $keep = ${SDK_PIN:0:7}"
}

# A signed channel folder the launcher can read as `HORIZON_SDK_BASE`: `<ch>/sdk-<commit>/`
# with the index, the checksums and the four linux slices it compiles with. Files are
# HARD-LINKED from the download cache (no second copy; ~247 MB), fetched only for a file
# that is absent or fails its checksum against `sdk.json`. The three tarball checksums are
# verified here with `sha256sum -c`; the launcher verifies `SHA256SUMS(.sig)` itself.
sha_of() { # name -> the sha256 sdk.json lists for it
    python3 - "$SDK_DIR/sdk.json" "$1" <<'PY'
import json, sys
try:
    print(json.load(open(sys.argv[1]))["assets"][sys.argv[2]]["sha256"])
except Exception:
    raise SystemExit(1)
PY
}

place_file() { # name, sha -> <ch>/sdk-<commit>/<name>, hard-linked from the cache
    local name=$1 sha=$2 dest=$CH_DEST/$1
    if [ -f "$dest" ] && [ "$(sha256sum "$dest" | cut -d' ' -f1)" = "$sha" ]; then return 0; fi
    rm -f "$dest"
    [ -f "$SDK_DL/$name" ] && ln "$SDK_DL/$name" "$dest" 2>/dev/null \
        || die "cannot hard-link $SDK_DL/$name into $CH_DEST (different filesystem? set HORIZON_SDK_DL to the campaign's cache)" 5
    [ "$(sha256sum "$dest" | cut -d' ' -f1)" = "$sha" ] \
        || die "$name in $SDK_DL does not match the sha256 $SDK_DIR/sdk.json lists" 5
}

materialise_channel() {
    local name sha sums
    CH_DEST=$SDK_CHANNEL/sdk-$SDK_PIN
    case "$SDK_CHANNEL" in *://*) die "SDK_CHANNEL=$SDK_CHANNEL is a URL; the channel materialiser needs a folder (unset HORIZON_SDK_BASE)" 5 ;; esac
    if [ ! -f "$SDK_DL/SHA256SUMS.sig" ]; then
        die "$SDK_DL/SHA256SUMS.sig is missing (the download cache may have been deleted); re-fetch the four small files (sdk.json, surface.json, SHA256SUMS, SHA256SUMS.sig) from $SDK_URL/ into $SDK_DL/ and run again" 5
    fi
    mkdir -p "$CH_DEST" || die "cannot create $CH_DEST" 3
    # The signed checksum list stays exactly the one the launcher's own cache carries.
    sums=$SDK_DL/SHA256SUMS
    for f in sdk.json surface.json SHA256SUMS SHA256SUMS.sig; do
        if [ ! -f "$CH_DEST/$f" ] || ! cmp -s "$CH_DEST/$f" "$SDK_DL/$f"; then
            [ -f "$SDK_DL/$f" ] || die "$SDK_DL/$f is missing; re-fetch it from $SDK_URL/$f into $SDK_DL/" 5
            ln -f "$SDK_DL/$f" "$CH_DEST/$f" 2>/dev/null || cp -p "$SDK_DL/$f" "$CH_DEST/$f" || die "cannot place $f in $CH_DEST" 5
        fi
    done
    # The launcher reads the v2 signature; expose both names.
    ln -f "$CH_DEST/SHA256SUMS.sig" "$CH_DEST/SHA256SUMS.v2.sig" 2>/dev/null \
        || cp -p "$CH_DEST/SHA256SUMS.sig" "$CH_DEST/SHA256SUMS.v2.sig"
    for name in api-source.tar.xz api-x86_64-unknown-linux-gnu.tar.xz \
                runtime-x86_64-unknown-linux-gnu.tar.xz engine-x86_64-unknown-linux-gnu.tar.xz; do
        sha=$(sha_of "$name") || die "SDK_DIR/sdk.json lists no $name" 5
        place_file "$name" "$sha"
    done
    ( cd "$CH_DEST" && sha256sum -c --quiet - <<<"$(grep -E '  (api-source\.tar\.xz|api-x86_64-unknown-linux-gnu\.tar\.xz|runtime-x86_64-unknown-linux-gnu\.tar\.xz)$' "$sums")" ) \
        >/dev/null || die "$CH_DEST: the three listed assets do not match SHA256SUMS" 5
    say "channel ready: $CH_DEST (4 files hard-linked, 3 checksums verified)"
}

# Everything the pin's build needs from the launcher's side, before `native-build`:
# the kept index (which bypasses the release lookup) and a local signed channel.
seed_sdk() { # tag
    mkdir -p "$SDK_CACHE" || die "cannot create $SDK_CACHE" 3
    seed_index "$1"
    case "$SDK_CHANNEL" in
        *://*) say "SDK channel is a URL ($SDK_CHANNEL); slices are fetched from it" ;;
        *)     materialise_channel ;;
    esac
}

# Where Minecraft 26.3's own files are. `prepare` reads them; it never downloads
# (that path wants a signed-in account that owns the game, which this box has
# not got). A Prism Launcher instance is what this machine has; the launcher
# resolves the launcher root from it.
minecraft_install() {
    local candidate
    if [ -n "${HORIZON_E2E_MINECRAFT:-}" ]; then echo "$HORIZON_E2E_MINECRAFT"; return 0; fi
    for candidate in \
        "$HOME/.local/share/PrismLauncher/instances/$RES_VERSION/minecraft" \
        "$HOME/.minecraft"; do
        [ -d "$candidate/versions" ] && { echo "$candidate"; return 0; }
        [ -d "$candidate/../libraries/com/mojang/minecraft/$RES_VERSION" ] && { echo "$candidate"; return 0; }
    done
    return 1
}

prepare_version() { # tag
    local tag=$1 mc
    prepared "$tag" && return 0
    mc=$(minecraft_install) || die "no Minecraft $RES_VERSION install found; set HORIZON_E2E_MINECRAFT to one (a prepared download needs a signed-in account, so this script never uses --download)" 7
    say "preparing $tag from $mc (one run, ~30 s, ~350 MB)"
    launcher prepare --version "$tag" --minecraft "$mc" --json >&2 \
        || die "horizon-launcher prepare failed" 7
    prepared "$tag" || die "$tag still reports unprepared after prepare" 7
}

ensure_instance() {
    local have
    have=$(launcher instance list --json 2>/dev/null \
        | python3 -c 'import json,sys
print(" ".join(i.get("id","") for i in json.load(sys.stdin)))')
    case " $have " in
        *" $INSTANCE "*) return 0 ;;
    esac
    say "creating instance $INSTANCE"
    launcher instance create "$INSTANCE" --json >&2 || die "instance create $INSTANCE failed" 8
}

# The version `INSTANCE` plays now, empty when it has never been given one.
instance_version() { # instance
    launcher instance list --json 2>/dev/null \
        | python3 -c 'import json,sys
want = sys.argv[1]
try: rows = json.load(sys.stdin)
except Exception: rows = []
print(next((i.get("version") or "" for i in rows if i.get("id") == want), ""))' "$1"
}

# Keep the instance on the Nightly of this script's pin, whatever it played before.
# `native-build` starts from the version the instance plays and `fit::judge`
# compares the package with that build's commit, so an instance left on a
# `native-0a875da-…` (or any other) build would judge a `$PIN` package as not made
# for it. `instance version` is idempotent; it only switches native mods off for an
# instance that *plays* a native build, and it skips that check when the version it
# names is exactly the one played (Play sets `self.version` after that check), which
# is how a stale native instance gets back onto a Nightly.
pin_instance() { # tag
    local tag=$1 now
    now=$(instance_version "$INSTANCE")
    [ "$now" = "$tag" ] && return 0
    say "instance $INSTANCE plays ${now:-nothing}; moving it to $tag (the commit native-build judges against)"
    launcher instance version "$INSTANCE" "$tag" --json >&2 \
        || die "instance version $INSTANCE $tag failed" 8
    now=$(instance_version "$INSTANCE")
    [ "$now" = "$tag" ] || die "instance $INSTANCE still plays ${now:-nothing} after instance version $tag" 8
}

# The `[native]` pins of a package, checked against the launcher's Nightly.
check_pins() { # port-dir
    local dir=$1 out game horizon mixins
    [ -f "$dir/horizon-mod.toml" ] || die "$dir has no horizon-mod.toml" 2
    out=$(python3 - "$dir/horizon-mod.toml" <<'PY'
import sys, tomllib
manifest = tomllib.load(open(sys.argv[1], "rb"))
native = manifest.get("native")
if not isinstance(native, dict):
    print("CONTENT-ONLY")
else:
    print(native.get("game", ""), native.get("horizon", ""), native.get("mixins", ""))
PY
) || die "cannot read $dir/horizon-mod.toml" 2
    if [ "$out" = CONTENT-ONLY ]; then
        die "$dir is a content-only package (no [native]); load it with --dev-mod content on a shared game, not with native-build" 5
    fi
    read -r game horizon mixins <<<"$out"
    [ "$game" = "$RES_VERSION" ] || die "$dir targets game $game, the launcher's Nightly is $RES_VERSION" 5
    [ "$horizon" = "$SDK_PIN" ] || die "$dir pins horizon $horizon, the launcher's Nightly is $SDK_PIN" 5
    [ "$mixins" = "$MIXINS_PIN" ] || die "$dir pins mixins $mixins, expected $MIXINS_PIN" 5
}

# Copy (hard link where the filesystem allows) one installed version out of the
# launcher's data folder. A native build is a small shim plus its shared
# libraries; hard links cost no second copy of the ~320 MB.
export_version() { # tag outdir
    local tag=$1 out=$2 f
    rm -rf "$out"
    mkdir -p "$out" || die "cannot create $out" 3
    for f in "$VERSIONS/$tag"/horizon-client "$VERSIONS/$tag"/horizon-ctl \
             "$VERSIONS/$tag"/lib*.so "$VERSIONS/$tag"/horizon-wasm-std.wasm \
             "$VERSIONS/$tag"/research-lock.json "$VERSIONS/$tag"/PLAY.txt; do
        [ -e "$f" ] || continue
        ln -f "$f" "$out/" 2>/dev/null || cp -a "$f" "$out/"
    done
    [ -d "$VERSIONS/$tag/horizon-native-mods" ] && cp -a "$VERSIONS/$tag/horizon-native-mods" "$out/"
    [ -f "$VERSIONS/$tag/native-mods.json" ] && cp -a "$VERSIONS/$tag/native-mods.json" "$out/"
    if ldd "$out/horizon-client" 2>/dev/null | grep -q 'not found'; then
        die "the exported game in $out misses a library: $(ldd "$out/horizon-client" | grep 'not found' | tr '\n' ' ')" 9
    fi
}

# The version `native-build` just produced for this mod: a tag that is new since
# the call, or — when the launcher reused a matching build — the newest tag
# whose packaged manifest is byte-identical to the port's.
built_tag() { # mod port-dir before-tags
    local mod=$1 dir=$2 before=$3 tag newest="" newest_t=0
    for tag in "$VERSIONS"/native-*; do
        [ -d "$tag" ] || continue
        tag=${tag##*/}
        case " $before " in *" $tag "*) ;; *) echo "$tag"; return 0 ;; esac
        [ -f "$VERSIONS/$tag/horizon-native-mods/$mod/horizon-mod.toml" ] || continue
        cmp -s "$VERSIONS/$tag/horizon-native-mods/$mod/horizon-mod.toml" "$dir/horizon-mod.toml" || continue
        local t
        t=$(stat -c %Y "$VERSIONS/$tag")
        if [ "$t" -gt "$newest_t" ]; then newest=$tag; newest_t=$t; fi
    done
    [ -n "$newest" ] && { echo "$newest"; return 0; }
    return 1
}

tags_now() {
    launcher versions --installed --json 2>/dev/null \
        | python3 -c 'import json,sys
print(" ".join(json.load(sys.stdin).get("installed",[])))'
}

build() {
    local mod="" port="" rebuild=0 isolated=0
    while [ $# -gt 0 ]; do
        case "$1" in
            --port) port=$2; shift 2 ;;
            --rebuild) rebuild=1; shift ;;
            --pin-isolated) isolated=1; shift ;;
            -*) die "unknown option $1" 64 ;;
            *) mod=$1; shift ;;
        esac
    done
    [ -n "$mod" ] || die "build needs a mod id" 64
    port=${port:-$ROOT/$mod}
    [ "$port" = "${port#/}" ] && port=$CAMPAIGN/$port
    [ -d "$port" ] || die "no port directory $port" 2
    # A per-pin instance: two pins never share one game (or one instance's
    # switch-off state) on this box.
    [ "$isolated" = 1 ] && INSTANCE=$mod-e2e-$PIN
    require_root
    ensure
    check_pins "$port"
    local tag before built out game ctl
    tag=$(nightly_tag)
    prepare_version "$tag"
    ensure_instance
    seed_sdk "$tag"
    pin_instance "$tag"
    if [ "$rebuild" = 1 ] && [ -d "$E2E_ROOT/$PIN/$mod" ]; then
        say "--rebuild: dropping the old export $E2E_ROOT/$PIN/$mod"
        rm -rf "$E2E_ROOT/$PIN/$mod" || die "cannot drop $E2E_ROOT/$PIN/$mod" 3
    fi
    before=$(tags_now)
    say "native-build $mod against $tag (instance $INSTANCE; the mod compiles; the game is prebuilt)"
    launcher native-build "$port" --instance "$INSTANCE" --trust-native-code --json >&2 \
        || die "horizon-launcher native-build failed for $mod" 10
    built=$(built_tag "$mod" "$port" "$before") \
        || die "native-build reported success but no version carries $mod" 10
    # The build must carry this port's pin, not whatever base the launcher picked:
    # a version whose record names another commit is refused, never exported.
    python3 - "$VERSIONS/$built/native-mods.json" "$mod" "$INSTANCE" "$SDK_PIN" <<'PY' \
        || die "native build $built is not a $SDK_PIN build for $mod (see the native-mods.json named above)" 10
import json, sys
path, mod, instance, pin = sys.argv[1:]
try:
    rec = json.load(open(path))
except Exception as error:
    print(f"{path}: unreadable record ({error})", file=sys.stderr); raise SystemExit(1)
horizon = rec.get("horizon", "")
mods = [m.get("id") for m in rec.get("mods", [])]
left = [l.get("id", l) if isinstance(l, dict) else l for l in rec.get("left_out", [])]
if horizon != pin:
    print(f"{path}: built on {horizon or 'no recorded commit'}, not {pin} (instance {instance})", file=sys.stderr); raise SystemExit(1)
if mod not in mods:
    print(f"{path}: built without {mod} (mods {mods}, left out {left})", file=sys.stderr); raise SystemExit(1)
if left:
    print(f"{path}: left out {left}, so the game would not be this port alone", file=sys.stderr); raise SystemExit(1)
print(f"native build {rec.get('base','?').rsplit('/',1)[-1]} on {horizon[:7]}: {mod} {dict((m['id'], m.get('version')) for m in rec.get('mods', []) if isinstance(m, dict)).get(mod)}", file=sys.stderr)
PY
    out=$E2E_ROOT/$PIN/$mod
    export_version "$built" "$out"
    export_version "$tag" "$E2E_ROOT/$PIN/control"
    say "built $built; exported to $out"
    game=$out/horizon-client
    ctl=$out/horizon-ctl
    env_block "$mod" "$game" "$ctl" "$E2E_ROOT/$PIN/control/horizon-client" \
              "$VERSIONS/$tag/.local/horizon-client/$RES_VERSION"
}

# The exports a port's e2e reads. `GAME`/`CTL` are the built pair; `CONTROL_GAME`
# is the *same* Nightly without the package, so a control leg differs from the
# modded leg in the package alone.
env_block() { # mod game ctl control-game resources
    local mod=$1
    printf 'export GAME=%q\n' "$2"
    printf 'export CTL=%q\n' "$3"
    printf 'export CONTROL_GAME=%q\n' "$4"
    printf 'export RES=%q\n' "$5"
    printf 'export HORIZON_RES=%q\n' "$5"
    printf 'export E2E_TMP=%q\n' "$E2E_ROOT/scratch"
    printf 'export SOCK=%q\n' "$E2E_ROOT/scratch/$mod-e2e.sock"
    printf 'export GSOCK=%q\n' "$E2E_ROOT/scratch/$mod-e2e-guest.sock"
}

paths() { # mod -> game ctl control resources
    local mod=$1 tag f
    tag=$(nightly_tag) || return 5
    [ -x "$E2E_ROOT/$PIN/$mod/horizon-client" ] || return 2
    [ -x "$E2E_ROOT/$PIN/control/horizon-client" ] || return 2
    echo "$E2E_ROOT/$PIN/$mod/horizon-client" \
         "$E2E_ROOT/$PIN/$mod/horizon-ctl" \
         "$E2E_ROOT/$PIN/control/horizon-client" \
         "$VERSIONS/$tag/.local/horizon-client/$RES_VERSION"
}

cmd_env() {
    local mod="" auto=0 game ctl control res
    while [ $# -gt 0 ]; do
        case "$1" in
            --auto) auto=1; shift ;;
            -*) die "unknown option $1" 64 ;;
            *) mod=$1; shift ;;
        esac
    done
    [ -n "$mod" ] || die "env needs a mod id" 64
    require_root
    # --auto is for `run`: build when there is no export, print when there is —
    # stdout stays the eval-able block either way (the build talks on stderr).
    if [ "$auto" = 1 ] && ! { read -r game ctl control res < <(paths "$mod" 2>/dev/null) && [ -x "$game" ]; }; then
        build "$mod" >&2 || die "build $mod failed" 10
    fi
    read -r game ctl control res < <(paths "$mod") \
        || die "no exported game for $mod; run: ${0##*/} build $mod" 2
    env_block "$mod" "$game" "$ctl" "$control" "$res"
}

cmd_verify() {
    require_root
    local bin=$LAUNCHER_DIR/horizon-launcher tag
    [ -x "$bin" ] || die "launcher not installed; run: ${0##*/} ensure" 2
    [ "$(sha256sum "$bin" | cut -d' ' -f1)" = "$LAUNCHER_BIN_SHA" ] || die "$bin does not match $LAUNCHER_BIN_SHA" 4
    verify_release "$LAUNCHER_DIR"
    "$bin" --version >&2 || die "$bin --version failed" 4
    tag=$(nightly_tag) || exit $?
    prepared "$tag" || die "$tag is not prepared (run: ${0##*/} build <mod>)" 7
    say "launcher $LAUNCHER_VERSION verified; $tag prepared at $VERSIONS/$tag"
    ls -1 "$E2E_ROOT/$PIN" 2>/dev/null >&2 || true
}

# Build (when the export is missing) and run the port's e2e inside a build-slot
# lease. The launcher leg compiles no cargo workspace, so `--step e2e` is the
# honest step: one job, no remote forwarding, and the lease keeps the campaign's
# concurrency accounting true.
cmd_run() {
    local mod="" port="" rebuild="" isolated=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --port) port=$2; shift 2 ;;
            --rebuild) rebuild=--rebuild; shift ;;
            --pin-isolated) isolated=--pin-isolated; shift ;;
            -*) die "unknown option $1" 64 ;;
            *) mod=$1; shift ;;
        esac
    done
    [ -n "$mod" ] || die "run needs a mod id" 64
    port=${port:-$ROOT/$mod}
    [ "$port" = "${port#/}" ] && port=$CAMPAIGN/$port
    [ -f "$port/tools/e2e.sh" ] || die "$port has no tools/e2e.sh" 2
    local game ctl control res
    if ! read -r game ctl control res < <(paths "$mod" 2>/dev/null) || [ ! -x "$game" ]; then
        build "$mod" --port "$port" $rebuild $isolated >&2 || die "build $mod failed" 10
        read -r game ctl control res < <(paths "$mod") || die "no export after building $mod" 10
    elif [ -n "$rebuild" ] || [ -n "$isolated" ]; then
        build "$mod" --port "$port" $rebuild $isolated >&2 || die "build $mod failed" 10
        read -r game ctl control res < <(paths "$mod") || die "no export after building $mod" 10
    fi
    # Exported (not merely set) so the slot runner's subshell inherits them.
    eval "$(env_block "$mod" "$game" "$ctl" "$control" "$res")"
    export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK GSOCK
    exec "$ROOT/tools/build-slot.sh" run --job "e2e-$mod" --port "ports/$mod" --step e2e -- \
        bash "$port/tools/e2e.sh"
}

case "${1:-}" in
    ensure) shift; ensure ;;
    build)  shift; build "$@" ;;
    env)    shift; cmd_env "$@" ;;
    run)    shift; cmd_run "$@" ;;
    # A hung leg used to leave a game and a ctl behind; `run` now reaps them
    # itself (e2e-guard.sh), and this is the manual entry point for a leg that
    # was killed from outside.
    reap)   shift; [ -n "${1:-}" ] || die "reap needs a mod id" 64
            exec "$ROOT/tools/e2e-guard.sh" reap --port "$1" ;;
    verify) shift; cmd_verify ;;
    seed)   shift; require_root; ensure; seed_sdk "$(nightly_tag)" ;;
    ""|-h|--help) sed -n '2,/^set /{/^#/s/^# \{0,1\}//p}' "$0" ;;
    *) die "unknown command $1 (ensure | seed | build | env | run | reap | verify)" 64 ;;
esac
