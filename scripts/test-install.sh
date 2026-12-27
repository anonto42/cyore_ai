#!/bin/sh
# Tests for install.sh (add-easy-install), against a fake release on disk: no network, and a
# temporary HOME, so your real ~/.cyore and shell rc files are never touched.
#
#   make test-install        (or: sh scripts/test-install.sh)
#
# The fake `cyore` is a tiny shell script that prints its version, packed exactly like a real
# release (cyore-vX.Y.Z-<target>.tar.gz + SHA256SUMS.txt). Cases: fresh install, already up to
# date, update to the latest, a corrupted download (refused), a local --binary, uninstall, the
# shell's own rc file (also when started from fish while $SHELL says sh).

set -eu

repo=$(cd "$(dirname "$0")/.." && pwd)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT INT TERM

target=x86_64-unknown-linux-musl
release="$root/release"
export HOME="$root/home"
export SHELL=/bin/bash
export CYORE_RELEASE_URL="file://$release"
export CYORE_TARGET=$target
unset CYORE_INSTALL_DIR CYORE_VERSION XDG_CONFIG_HOME ZDOTDIR || true
mkdir -p "$HOME/.config/cyore"
echo "[ssh]" >"$HOME/.config/cyore/skills.txt"

bin="$HOME/.cyore/bin/cyore"
passed=0
ok() {
    passed=$((passed + 1))
    printf '  ok   %s\n' "$1"
}
die() {
    printf '  FAIL %s\n' "$1" >&2
    exit 1
}

# set_latest VERSION: GitHub's /releases/latest/download/ now serves that release's install.sh.
set_latest() {
    mkdir -p "$release/latest/download"
    cp "$release/download/v$1/install.sh" "$release/latest/download/install.sh"
}

# make_release VERSION [corrupt]: a fake release, and an install.sh stamped with VERSION (what
# the release workflow does), served as "the latest" from $release/latest/download/.
make_release() {
    v=$1
    dir="$release/download/v$v"
    pkg="$root/pkg/cyore-v$v-$target"
    mkdir -p "$dir" "$pkg"
    printf '#!/bin/sh\necho "cyore %s"\n' "$v" >"$pkg/cyore"
    chmod 755 "$pkg/cyore"
    tar -czf "$dir/cyore-v$v-$target.tar.gz" -C "$root/pkg" "cyore-v$v-$target"
    (cd "$dir" && sha256sum -- *.tar.gz >SHA256SUMS.txt)
    if [ "${2:-}" = corrupt ]; then
        printf 'tampered' >>"$dir/cyore-v$v-$target.tar.gz"
    fi
    sed "s/^STAMPED_VERSION=.*/STAMPED_VERSION=\"$v\"/" "$repo/install.sh" >"$dir/install.sh"
}


echo "install.sh tests"

make_release 1.0.0
make_release 1.1.0
make_release 1.2.0 corrupt

# 1. Fresh install of a pinned version, PATH line added once.
out=$(sh "$repo/install.sh" --version 1.0.0)
[ "$("$bin" --version)" = "cyore 1.0.0" ] || die "fresh install: $out"
[ "$(grep -c '^# cyore$' "$HOME/.bashrc")" = 1 ] || die "PATH line not added once"
grep -q "export PATH=\"$HOME/.cyore/bin:\$PATH\"" "$HOME/.bashrc" || die "PATH line wrong"
ok "fresh install of 1.0.0, PATH line in ~/.bashrc"

# 2. The same version again: nothing to do, still one PATH line.
out=$(sh "$repo/install.sh" --version v1.0.0)
echo "$out" | grep -q "up to date" || die "same version: $out"
[ "$(grep -c '^# cyore$' "$HOME/.bashrc")" = 1 ] || die "PATH line added twice"
ok "same version: already up to date"

# 3. The latest release's own script, no options: updates to its version.
out=$(sh "$release/download/v1.1.0/install.sh")
[ "$("$bin" --version)" = "cyore 1.1.0" ] || die "update: $out"
echo "$out" | grep -q "Checksum OK" || die "no checksum message: $out"
ok "latest script updates 1.0.0 to 1.1.0, checksum checked"

# 4. A corrupted archive is refused and the installed binary is left alone.
if out=$(sh "$repo/install.sh" --version 1.2.0 2>&1); then
    die "corrupted archive was installed: $out"
fi
echo "$out" | grep -q "checksum mismatch" || die "corrupt: $out"
[ "$("$bin" --version)" = "cyore 1.1.0" ] || die "corrupt download replaced the binary"
ok "corrupted download refused, 1.1.0 kept"

# 5. --force reinstalls; --binary installs a local file; --dir puts it elsewhere.
out=$(sh "$repo/install.sh" --version 1.1.0 --force)
echo "$out" | grep -q "Installed Cyore 1.1.0" || die "--force: $out"
local_build="$root/pkg/cyore-v1.0.0-$target/cyore"
sh "$repo/install.sh" --binary "$local_build" --dir "$root/other" --no-modify-path >/dev/null
[ "$("$root/other/cyore" --version)" = "cyore 1.0.0" ] || die "--binary --dir"
ok "--force, --binary and --dir"

# 6. Bad options fail clearly.
if sh "$repo/install.sh" --nope >/dev/null 2>&1; then die "unknown option accepted"; fi
ok "unknown option refused"

# 7. Uninstall: binary and PATH line gone, settings kept, other lines of the rc file kept.
echo "alias ll='ls -l'" >>"$HOME/.bashrc"
out=$(sh "$repo/install.sh" --uninstall)
[ ! -e "$bin" ] || die "uninstall left the binary"
! grep -q '^# cyore$' "$HOME/.bashrc" || die "uninstall left the PATH line"
grep -q "alias ll" "$HOME/.bashrc" || die "uninstall removed other lines"
[ -f "$HOME/.config/cyore/skills.txt" ] || die "uninstall removed settings"
ok "uninstall removes binary and PATH line, keeps settings"

# 8. zsh and fish get their own rc files.
SHELL=/bin/zsh sh "$repo/install.sh" --version 1.1.0 >/dev/null
grep -q '^# cyore$' "$HOME/.zshrc" || die "zsh rc"
SHELL=/usr/bin/fish sh "$repo/install.sh" --version 1.1.0 --force >/dev/null
grep -q "fish_add_path $HOME/.cyore/bin" "$HOME/.config/fish/config.fish" || die "fish rc"
SHELL=/bin/zsh sh "$repo/install.sh" --uninstall >/dev/null
! grep -q '^# cyore$' "$HOME/.zshrc" "$HOME/.config/fish/config.fish" || die "uninstall zsh/fish"
ok "zsh and fish rc files, both cleaned on uninstall"

# 9. Started from fish while $SHELL says sh (Kali NetHunter's chroot): the shell that ran the
# installer wins, so the line goes to fish's config, not ~/.profile, and the hint is fish's.
mkdir -p "$root/fakebin"
ln -sf "$(command -v sh)" "$root/fakebin/fish"
# `; :` keeps fish (really sh) alive as the parent instead of exec'ing the installer.
# shellcheck disable=SC2016
out=$(SHELL=/bin/sh "$root/fakebin/fish" -c 'sh "$1" --version 1.1.0 --force; :' fish "$repo/install.sh")
grep -q "fish_add_path $HOME/.cyore/bin" "$HOME/.config/fish/config.fish" || die "fish parent: $out"
! grep -qs '^# cyore$' "$HOME/.profile" || die "fish parent wrote ~/.profile"
echo "$out" | grep -q "run: fish_add_path $HOME/.cyore/bin" || die "fish hint: $out"
sh "$repo/install.sh" --uninstall >/dev/null
ok "started from fish with SHELL=sh: fish config and a fish hint"

# 10. The language model: asked for after an install, left out with --no-model, taken away with
# uninstall, and a failed download leaves Cyore installed. (The fakes above are like versions
# before 0.21, which do not know `model install --yes`: it was never run for them.)
log="$root/model.log"
fake="$root/fake-cyore"
cat >"$fake" <<EOF
#!/bin/sh
case "\$*" in
    --version) echo "cyore 2.0.0" ;;
    --help) echo "  cyore model install --yes" ;;
    model*) echo "\$*" >>"$log"; [ ! -e "$root/offline" ] ;;
esac
EOF
chmod 755 "$fake"
sh "$repo/install.sh" --binary "$fake" --no-model >/dev/null
CYORE_NO_MODEL=1 sh "$repo/install.sh" --binary "$fake" >/dev/null
[ ! -e "$log" ] || die "--no-model still asked for the model"
sh "$repo/install.sh" --binary "$fake" >/dev/null
[ "$(cat "$log")" = "model install --yes" ] || die "the model was not installed"
touch "$root/offline"
out=$(sh "$repo/install.sh" --binary "$fake") || die "a failed model download failed the install"
echo "$out" | grep -q "works without its language model" || die "failed model: $out"
sh "$repo/install.sh" --uninstall >/dev/null
tail -n 1 "$log" | grep -q "model remove --yes" || die "uninstall kept the model"
[ ! -e "$bin" ] || die "uninstall with a model left the binary"
ok "language model: installed, --no-model, failed download, uninstall"

# 11. `cyore upgrade` with a real cyore (CYORE_BIN, set by `make test-install`): up to date, "n"
# changes nothing, "y" runs the latest release's installer for the binary's own folder.
if [ -n "${CYORE_BIN:-}" ]; then
    real=$("$CYORE_BIN" --version | awk '{print $2}')
    up="$root/upgrade/bin"
    mkdir -p "$up"
    cp "$CYORE_BIN" "$up/cyore"
    make_release "$real"
    set_latest "$real"
    out=$("$up/cyore" upgrade </dev/null)
    echo "$out" | grep -q "up to date" || die "upgrade, same version: $out"
    make_release 99.0.0
    set_latest 99.0.0
    out=$(echo n | "$up/cyore" upgrade)
    echo "$out" | grep -q "Not upgraded" || die "upgrade, answered n: $out"
    [ "$("$up/cyore" --version)" = "cyore $real" ] || die "n still changed the binary"
    out=$(echo y | "$up/cyore" upgrade)
    [ "$("$up/cyore" --version)" = "cyore 99.0.0" ] || die "upgrade, answered y: $out"
    ok "cyore upgrade: up to date, n keeps $real, y installs 99.0.0"
else
    echo "  skip cyore upgrade (set CYORE_BIN, or run make test-install)"
fi

echo "all $passed install.sh tests passed"
