#!/bin/sh
# Cyore installer for Linux and macOS (add-easy-install).
#
#   curl -fsSL https://github.com/anonto42/cyore_ai/releases/latest/download/install.sh | sh
#
# What it does, step by step:
#   1. finds your system (Linux x86_64 / ARM64, macOS Apple Silicon) with `uname`;
#   2. picks the version: the release this script came from, or --version X.Y.Z;
#   3. says "already up to date" and stops if that version is already installed;
#   4. downloads the release archive and SHA256SUMS.txt from GitHub Releases and refuses to
#      install if the archive's checksum does not match;
#   5. puts `cyore` in ~/.cyore/bin (no sudo), replacing an old one in one step;
#   6. adds ~/.cyore/bin to your PATH once (a `# cyore` line in your shell's rc file);
#   7. downloads Cyore's language model (about 560 MB, once, checksum checked) into
#      ~/.local/share/cyore. --no-model leaves it out; Cyore works without it.
# Your shortcuts and learned tools (~/.config/cyore) are never touched.
# Running it again updates Cyore; `cyore upgrade` does the same from inside Cyore.

set -eu

REPO="anonto42/cyore_ai"
# The release this copy belongs to. The release workflow writes it in (a copy straight from the
# repository has none, and then asks GitHub which release is the latest).
STAMPED_VERSION=""

# Where releases live. CYORE_RELEASE_URL lets the tests use a fake release on disk (file://).
RELEASE_URL="${CYORE_RELEASE_URL:-https://github.com/$REPO/releases}"
INSTALL_DIR="${CYORE_INSTALL_DIR:-$HOME/.cyore/bin}"
VERSION="${CYORE_VERSION:-}"
BINARY=""
MODIFY_PATH=1
MODEL=1
[ -z "${CYORE_NO_MODEL:-}" ] || MODEL=0
FORCE=0
ACTION=install

usage() {
    cat <<'EOF'
Install or update Cyore (Linux, macOS).

Usage: install.sh [OPTIONS]

Options:
  -v, --version X.Y.Z   Install this version (default: the latest release)
  -d, --dir DIR         Install into DIR (default: ~/.cyore/bin, or $CYORE_INSTALL_DIR)
  -b, --binary FILE     Install this local cyore file instead of downloading (make install)
      --force           Reinstall even if this version is already installed
      --no-modify-path  Do not add the folder to PATH in your shell's rc file
      --no-model        Do not download the language model (about 560 MB; or CYORE_NO_MODEL=1)
      --uninstall       Remove cyore, its language model and the PATH line (keeps ~/.config/cyore)
  -h, --help            Show this message

With curl: curl -fsSL .../install.sh | sh -s -- --version 0.9.0
EOF
}

say() { printf '%s\n' "$*"; }
fail() {
    printf 'cyore install: %s\n' "$*" >&2
    exit 1
}

while [ $# -gt 0 ]; do
    case "$1" in
        -v | --version)
            [ $# -ge 2 ] || fail "$1 needs a version, e.g. 0.9.0"
            VERSION=$2
            shift 2
            ;;
        -d | --dir)
            [ $# -ge 2 ] || fail "$1 needs a folder"
            INSTALL_DIR=$2
            shift 2
            ;;
        -b | --binary)
            [ $# -ge 2 ] || fail "$1 needs a file"
            BINARY=$2
            shift 2
            ;;
        --force) FORCE=1; shift ;;
        --no-modify-path) MODIFY_PATH=0; shift ;;
        --no-model) MODEL=0; shift ;;
        --uninstall) ACTION=uninstall; shift ;;
        -h | --help) usage; exit 0 ;;
        *) fail "unknown option '$1' (see --help)" ;;
    esac
done

# ---- helpers ---------------------------------------------------------------------------------

has() { command -v "$1" >/dev/null 2>&1; }

# download URL FILE
download() {
    if has curl; then
        curl -fsSL --retry 2 -o "$2" "$1" || fail "could not download $1"
    elif has wget; then
        wget -q -O "$2" "$1" || fail "could not download $1"
    else
        fail "needs curl or wget to download Cyore"
    fi
}

# sha256 FILE: the file's SHA-256 in hex.
sha256() {
    if has sha256sum; then
        sha256sum "$1" | awk '{print $1}'
    elif has shasum; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        fail "needs sha256sum or shasum to check the download"
    fi
}

# The release archive name part for this computer (CYORE_TARGET overrides, for the tests).
detect_target() {
    if [ -n "${CYORE_TARGET:-}" ]; then
        printf '%s' "$CYORE_TARGET"
        return
    fi
    os=$(uname -s)
    arch=$(uname -m)
    case "$os" in
        Linux) os=linux ;;
        Darwin) os=darwin ;;
        MINGW* | MSYS* | CYGWIN*)
            fail "on Windows, use PowerShell: irm https://github.com/$REPO/releases/latest/download/install.ps1 | iex"
            ;;
        *) fail "there is no Cyore release for $os" ;;
    esac
    case "$arch" in
        x86_64 | amd64) arch=x86_64 ;;
        aarch64 | arm64) arch=aarch64 ;;
        *) fail "there is no Cyore release for the $arch processor" ;;
    esac
    # An Apple Silicon Mac running this shell under Rosetta reports x86_64.
    if [ "$os" = darwin ] && [ "$arch" = x86_64 ] &&
        [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = 1 ]; then
        arch=aarch64
    fi
    case "$os-$arch" in
        linux-x86_64) printf 'x86_64-unknown-linux-musl' ;;
        linux-aarch64) printf 'aarch64-unknown-linux-musl' ;;
        darwin-aarch64) printf 'aarch64-apple-darwin' ;;
        darwin-x86_64) fail "there is no release for Intel Macs yet: build from source (make install)" ;;
    esac
}

# The latest release's version, from where GitHub's /releases/latest redirects to (no API, no
# rate limit). Only needed for a copy of this script without a stamped version.
latest_version() {
    has curl || fail "needs curl to find the latest release (or pass --version X.Y.Z)"
    url=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$RELEASE_URL/latest") ||
        fail "could not reach $RELEASE_URL"
    tag=${url##*/}
    case "$tag" in
        v[0-9]*) printf '%s' "${tag#v}" ;;
        *) fail "could not find the latest release (pass --version X.Y.Z)" ;;
    esac
}

# The installed cyore's version ("" if none, or too old to have --version).
installed_version() {
    if [ -x "$INSTALL_DIR/cyore" ]; then
        "$INSTALL_DIR/cyore" --version </dev/null 2>/dev/null | awk '$1 == "cyore" {print $2; exit}' || true
    fi
}

# The shell the user types in: the one that started this script (`curl … | sh` runs sh as a
# child of that shell), else $SHELL. $SHELL alone is not enough: in a chroot such as Kali
# NetHunter it can be Android's sh while the terminal runs fish, and the PATH line then went to
# ~/.profile, which fish never reads (fix-tablet-findings).
user_shell() {
    parent=""
    if [ -r "/proc/$PPID/comm" ]; then
        parent=$(cat "/proc/$PPID/comm" 2>/dev/null || true)
    else
        parent=$(ps -o comm= -p "$PPID" 2>/dev/null || true)
    fi
    # A login shell's name starts with "-" ("-zsh"); ps may print a path.
    parent=$(basename "${parent#-}" 2>/dev/null || true)
    case "$parent" in
        zsh | bash | fish) printf '%s' "$parent" ;;
        *) basename "${SHELL:-sh}" ;;
    esac
}

# The shell rc file to put the PATH line in, and that line.
rc_file() {
    case "$(user_shell)" in
        zsh) printf '%s' "${ZDOTDIR:-$HOME}/.zshrc" ;;
        bash)
            if [ "$(uname -s)" = Darwin ]; then
                printf '%s' "$HOME/.bash_profile"
            else
                printf '%s' "$HOME/.bashrc"
            fi
            ;;
        fish) printf '%s' "${XDG_CONFIG_HOME:-$HOME/.config}/fish/config.fish" ;;
        *) printf '%s' "$HOME/.profile" ;;
    esac
}

path_line() {
    # $PATH stays literal: the rc file expands it each time the shell starts.
    # shellcheck disable=SC2016
    case "$(user_shell)" in
        fish) printf 'fish_add_path %s' "$INSTALL_DIR" ;;
        *) printf 'export PATH="%s:$PATH"' "$INSTALL_DIR" ;;
    esac
}

# Every rc file a PATH line may have been written to (for --uninstall).
all_rc_files() {
    printf '%s\n' "${ZDOTDIR:-$HOME}/.zshrc" "$HOME/.bashrc" "$HOME/.bash_profile" \
        "${XDG_CONFIG_HOME:-$HOME/.config}/fish/config.fish" "$HOME/.profile"
}

add_to_path() {
    case ":$PATH:" in
        *":$INSTALL_DIR:"*) return ;;
    esac
    if [ "$MODIFY_PATH" = 0 ]; then
        say "Add $INSTALL_DIR to your PATH to run cyore from anywhere."
        return
    fi
    rc=$(rc_file)
    if ! grep -qs '^# cyore$' "$rc"; then
        mkdir -p "$(dirname "$rc")"
        printf '\n# cyore\n%s\n' "$(path_line)" >>"$rc"
        say "Added $INSTALL_DIR to your PATH in $rc."
    fi
    # The command to use cyore right away, in the user's own shell's syntax: fish has no
    # `export PATH=…`.
    if [ "$(user_shell)" = fish ]; then
        now="fish_add_path $INSTALL_DIR"
    else
        now="export PATH=\"$INSTALL_DIR:\$PATH\""
    fi
    say "Open a new terminal (or run: $now) to use cyore."
}

# The language model, once Cyore itself is in place. Its size, address and checksum are pinned in
# cyore, which checks them. A failure leaves a working Cyore, and the next run continues it.
add_model() {
    [ "$MODEL" = 1 ] || return 0
    # Versions before 0.21 would read this as a request.
    if "$INSTALL_DIR/cyore" --help </dev/null 2>/dev/null | grep -q 'model install --yes'; then
        "$INSTALL_DIR/cyore" model install --yes </dev/null ||
            say "Cyore works without its language model. To try again: cyore model install"
    fi
}

# ---- uninstall -------------------------------------------------------------------------------

if [ "$ACTION" = uninstall ]; then
    if [ -e "$INSTALL_DIR/cyore" ]; then
        if "$INSTALL_DIR/cyore" --help </dev/null 2>/dev/null | grep -q 'model install --yes'; then
            "$INSTALL_DIR/cyore" model remove --yes </dev/null || true
        fi
        rm -f "$INSTALL_DIR/cyore"
        say "Removed $INSTALL_DIR/cyore."
    else
        say "Cyore is not installed in $INSTALL_DIR."
    fi
    rmdir "$INSTALL_DIR" 2>/dev/null || true
    rmdir "$(dirname "$INSTALL_DIR")" 2>/dev/null || true
    # Remove the `# cyore` marker and the line after it; keep everything else as it was.
    for rc in $(all_rc_files); do
        if grep -qs '^# cyore$' "$rc"; then
            kept=$(awk 'skip { skip = 0; next } /^# cyore$/ { skip = 1; next } { print }' "$rc")
            printf '%s\n' "$kept" >"$rc"
            say "Removed the PATH line from $rc."
        fi
    done
    say "Your shortcuts and learned tools in ${XDG_CONFIG_HOME:-$HOME/.config}/cyore were kept."
    exit 0
fi

# ---- install ---------------------------------------------------------------------------------

tmp=$(mktemp -d 2>/dev/null || mktemp -d -t cyore)
trap 'rm -rf "$tmp"' EXIT INT TERM

if [ -n "$BINARY" ]; then
    [ -f "$BINARY" ] || fail "no such file: $BINARY"
    source_file=$BINARY
    VERSION=$("$BINARY" --version </dev/null 2>/dev/null | awk '$1 == "cyore" {print $2; exit}' || true)
else
    VERSION=${VERSION#v}
    if [ -z "$VERSION" ]; then
        VERSION=${STAMPED_VERSION:-$(latest_version)}
    fi
    current=$(installed_version)
    if [ "$FORCE" = 0 ] && [ "$current" = "$VERSION" ]; then
        say "Cyore $VERSION is already installed in $INSTALL_DIR: up to date."
        add_to_path
        add_model
        exit 0
    fi
    target=$(detect_target)
    tag="v$VERSION"
    archive="cyore-$tag-$target.tar.gz"
    say "Downloading Cyore $VERSION for $target..."
    download "$RELEASE_URL/download/$tag/$archive" "$tmp/$archive"
    download "$RELEASE_URL/download/$tag/SHA256SUMS.txt" "$tmp/SHA256SUMS.txt"
    # Check the archive against the release's list before unpacking anything.
    expected=$(awk -v f="$archive" '$2 == f || $2 == "*" f { print $1; exit }' "$tmp/SHA256SUMS.txt")
    [ -n "$expected" ] || fail "SHA256SUMS.txt has no line for $archive"
    actual=$(sha256 "$tmp/$archive")
    if [ "$expected" != "$actual" ]; then
        fail "checksum mismatch for $archive (expected $expected, got $actual): nothing was installed"
    fi
    say "Checksum OK."
    tar -xzf "$tmp/$archive" -C "$tmp"
    source_file="$tmp/cyore-$tag-$target/cyore"
    [ -f "$source_file" ] || fail "the archive has no cyore binary"
fi

# Copy next to the old binary, then rename over it: one step, and safe while cyore is running.
mkdir -p "$INSTALL_DIR"
cp "$source_file" "$INSTALL_DIR/.cyore.new"
chmod 755 "$INSTALL_DIR/.cyore.new"
mv -f "$INSTALL_DIR/.cyore.new" "$INSTALL_DIR/cyore"

say "Installed Cyore ${VERSION:-(local build)} to $INSTALL_DIR/cyore."
add_to_path
add_model
say "Run: cyore    (update later with: cyore upgrade)"
