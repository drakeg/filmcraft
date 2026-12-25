#!/usr/bin/env bash
# MM-REL-1 custom stable release helper (fork-local; not used by upstream packaging).
#
# Subcommands. Every one reads or writes only the paths it is given, never launches, quits
# or restarts FilmCraft, and never touches projects or settings.
#
#   custom-release.sh zip-sha   ZIP EXPECTED_SHA256
#       Fail unless ZIP's SHA-256 equals EXPECTED_SHA256 (the recorded release identity).
#   custom-release.sh tree-hash APP
#       Print a deterministic SHA-256 over every file and symlink in APP (path, mode, content).
#   custom-release.sh plist-version APP EXPECTED_VERSION
#       Fail unless APP/Contents/Info.plist CFBundleShortVersionString equals EXPECTED_VERSION.
#   custom-release.sh signature APP
#       Run codesign --verify --deep --strict and spctl --assess. Needs macOS; on any other host
#       it exits 2 with "NOT RUN" so the gate fails closed.
#   custom-release.sh exclude-check APP
#       Exit 0 only when no process runs an executable inside APP. Exit 3 when one does, and
#       exit 2 when the process list cannot be read (ps fails), so an unknown state never passes.
#       APP must exist. A relative or symlinked APP is also matched by its resolved path.
#       This is a point-in-time check: it is not race-free against a launch that follows it.
#   custom-release.sh backup APP BACKUP_DIR
#       Copy APP into BACKUP_DIR/<basename>, which must not exist, and verify the copy's tree hash
#       equals APP's. Writes BACKUP_DIR/<basename>.tree-sha256 with the recorded hash.
#   custom-release.sh restore BACKUP_APP APP
#       Refuse unless APP passes exclude-check and BACKUP_APP matches its recorded tree hash.
#       Move the current APP aside to APP.replaced-<UTC stamp>, copy BACKUP_APP into place, verify
#       the hash, and move the aside copy back if the copy fails verification.
#
# Exit codes: 0 ok, 1 verification failed, 2 usage or unavailable host tool (NOT RUN), 3 app running.
set -euo pipefail

die() { printf 'error: %s\n' "$*" >&2; exit "${2:-1}"; }
usage() { awk 'NR > 1 { if (!/^#/) exit; print }' "$0"; exit 2; }

[[ $# -ge 1 ]] || usage
cmd="$1"; shift

# SHA-256 of stdin, as bare hex. Stock macOS ships shasum, not sha256sum; Linux may have either.
sha256_stdin() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum | cut -d' ' -f1
  elif command -v shasum >/dev/null 2>&1; then shasum -a 256 | cut -d' ' -f1
  else die 'no SHA-256 tool found (need sha256sum or shasum)' 2
  fi
}

tree_hash() {
  local dir="$1"
  [[ -d "$dir" && ! -L "$dir" ]] || die "not a directory: $dir" 2
  # Called from `if` conditions too, where `set -e` is off: each failure exits explicitly, so an
  # unreadable file fails the hash instead of being recorded with an empty digest.
  (
    cd "$dir" || exit 1
    # Files: mode, path and content digest. Symlinks: path and target. Sorted for determinism.
    {
      find . -type f -print0 | sort -z | while IFS= read -r -d '' f; do
        mode="$(stat -c %a "$f" 2>/dev/null || stat -f %Lp "$f")" || exit 1
        digest="$(sha256_stdin < "$f")" || exit 1
        printf 'F %s %s %s\n' "$mode" "$f" "$digest"
      done || exit 1
      find . -type l -print0 | sort -z | while IFS= read -r -d '' l; do
        target="$(readlink "$l")" || exit 1
        printf 'L %s -> %s\n' "$l" "$target"
      done || exit 1
    } | sha256_stdin
  )
}

# Process paths: list running executables whose path starts with APP/. Uses ps, which works on
# macOS and Linux alike.
# Fails closed: if ps cannot list processes, the check is unavailable (exit 2), never "nothing running".
# The app path goes in through the environment so this grep's own argv never matches.
running_under() {
  local app="$1" procs real
  [[ -d "$app" ]] || die "not an app bundle directory: $app" 2
  # ps reports the path a process was started with. Match the absolute path as given and the
  # path with symlinks resolved, so `./FilmCraft.app` or a linked parent cannot hide a process.
  real="$(cd -- "$app" && pwd -P)" || die "cannot resolve: $app" 2
  app="$(cd -- "$(dirname -- "$app")" && pwd -L)/$(basename -- "$app")"
  procs="$(ps -axo pid=,command=)" || die 'cannot list processes with ps; not checking exclusion' 2
  printf '%s\n' "$procs" | APP_PREFIX="$app/" REAL_PREFIX="$real/" awk '
    (index($0, ENVIRON["APP_PREFIX"]) > 0 || index($0, ENVIRON["REAL_PREFIX"]) > 0) && index($0, "custom-release.sh") == 0 { print }
  '
}

case "$cmd" in
  zip-sha)
    [[ $# -eq 2 ]] || usage
    [[ -f "$1" && ! -L "$1" ]] || die "not a regular file: $1" 2
    [[ "$2" =~ ^[0-9a-f]{64}$ ]] || die 'EXPECTED_SHA256 must be 64 lowercase hex characters' 2
    actual="$(sha256_stdin < "$1")"
    [[ "$actual" == "$2" ]] || die "zip SHA-256 mismatch: expected $2, got $actual"
    echo "ok: zip sha256 $actual"
    ;;

  tree-hash)
    [[ $# -eq 1 ]] || usage
    tree_hash "$1"
    ;;

  plist-version)
    [[ $# -eq 2 ]] || usage
    plist="$1/Contents/Info.plist"
    [[ -f "$plist" ]] || die "missing Info.plist: $plist"
    # plistlib runs in isolated mode so nothing in the bundle or cwd can shadow the stdlib.
    got="$(python3 -I -c 'import plistlib,sys; print(plistlib.load(open(sys.argv[1],"rb")).get("CFBundleShortVersionString",""))' "$plist")"
    [[ "$got" == "$2" ]] || die "bundle version mismatch: expected $2, got '${got}'"
    echo "ok: bundle version $got"
    ;;

  signature)
    [[ $# -eq 1 ]] || usage
    if [[ "$(uname -s)" != Darwin ]] || ! command -v codesign >/dev/null || ! command -v spctl >/dev/null; then
      echo 'NOT RUN: codesign and spctl need macOS; signature gate not satisfied on this host' >&2
      exit 2
    fi
    codesign --verify --deep --strict --verbose=2 "$1"
    spctl --assess --type execute --verbose=4 "$1"
    echo 'ok: signature and Gatekeeper assessment'
    ;;

  exclude-check)
    [[ $# -eq 1 ]] || usage
    app="${1%/}"
    hits="$(running_under "$app")"
    if [[ -n "$hits" ]]; then
      printf 'FilmCraft or a helper is running from %s; not replacing it:\n%s\n' "$app" "$hits" >&2
      exit 3
    fi
    echo "ok: nothing running from $app (point-in-time check)"
    ;;

  backup)
    [[ $# -eq 2 ]] || usage
    app="${1%/}"; dest="${2%/}"
    [[ -d "$app" && ! -L "$app" ]] || die "not an app bundle directory: $app" 2
    [[ -d "$dest" ]] || die "backup directory must exist: $dest" 2
    name="$(basename -- "$app")"
    target="$dest/$name"
    [[ ! -e "$target" && ! -L "$target" ]] || die "refusing to overwrite existing backup: $target"
    src_hash="$(tree_hash "$app")"
    cp -a -- "$app" "$target"
    dst_hash="$(tree_hash "$target")"
    [[ "$src_hash" == "$dst_hash" ]] || { rm -rf -- "$target"; die 'backup copy does not match source tree hash'; }
    printf '%s\n' "$dst_hash" > "$dest/$name.tree-sha256"
    echo "ok: backup $target tree sha256 $dst_hash"
    ;;

  restore)
    [[ $# -eq 2 ]] || usage
    backup="${1%/}"; app="${2%/}"
    recorded_file="$(dirname -- "$backup")/$(basename -- "$backup").tree-sha256"
    [[ -f "$recorded_file" ]] || die "missing recorded backup hash: $recorded_file" 2
    recorded="$(cat -- "$recorded_file")"
    [[ "$(tree_hash "$backup")" == "$recorded" ]] || die 'backup tree hash does not match its record; not restoring'
    bash "$0" exclude-check "$app"
    aside="$app.replaced-$(date -u +%Y%m%dT%H%M%SZ)"
    [[ ! -e "$aside" ]] || die "aside path exists: $aside"
    mv -- "$app" "$aside"
    if cp -a -- "$backup" "$app" && [[ "$(tree_hash "$app")" == "$recorded" ]]; then
      echo "ok: restored $app from backup; replaced copy kept at $aside"
    else
      rm -rf -- "$app"
      mv -- "$aside" "$app"
      die 'restore verification failed; the original was put back'
    fi
    ;;

  -h | --help | help)
    usage
    ;;

  *)
    die "unknown subcommand: $cmd" 2
    ;;
esac
