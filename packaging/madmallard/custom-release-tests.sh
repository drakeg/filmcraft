#!/usr/bin/env bash
# Behaviour tests for custom-release.sh. Builds fixture bundles in a temp directory, never touches
# a real install, and removes its fixtures and any background process on exit.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SCRIPT="$HERE/custom-release.sh"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/mm-rel-1-tests.XXXXXX")"
PIDS=()
cleanup() {
  for p in "${PIDS[@]:-}"; do kill "$p" 2>/dev/null || true; done
  rm -rf -- "$WORK"
}
trap cleanup EXIT

pass=0
fail=0
check() { # check NAME COMMAND...
  local name="$1"; shift
  if "$@" >"$WORK/out" 2>&1; then pass=$((pass + 1)); echo "ok   $name"
  else fail=$((fail + 1)); echo "FAIL $name"; sed 's/^/     /' "$WORK/out"; fi
}
expect_fail() { # expect_fail NAME CODE COMMAND...
  local name="$1" code="$2"; shift 2
  set +e; "$@" >"$WORK/out" 2>&1; local rc=$?; set -e
  if [[ $rc -eq $code ]]; then pass=$((pass + 1)); echo "ok   $name (exit $rc)"
  else fail=$((fail + 1)); echo "FAIL $name: expected exit $code, got $rc"; sed 's/^/     /' "$WORK/out"; fi
}

make_app() { # make_app DIR VERSION
  local dir="$1" version="$2"
  mkdir -p "$dir/Contents/MacOS" "$dir/Contents/Resources"
  python3 -I -c 'import plistlib,sys; plistlib.dump({"CFBundleShortVersionString": sys.argv[2], "CFBundleExecutable": "filmcraft"}, open(sys.argv[1],"wb"))' \
    "$dir/Contents/Info.plist" "$version"
  printf 'binary %s\n' "$version" > "$dir/Contents/MacOS/filmcraft"
  chmod 755 "$dir/Contents/MacOS/filmcraft"
  printf 'asset\n' > "$dir/Contents/Resources/asset.bin"
  ln -s asset.bin "$dir/Contents/Resources/alias"
}

# sha_file FILE: SHA-256 hex with whichever tool this host has (sha256sum or shasum -a 256).
sha_file() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# toolbin DIR [TOOL...]: a PATH dir linking every executable from the original PATH except the
# named ones. Lets a test run the helper as if a tool were missing, or as if ps were broken.
# Such runs use `env -i`: an exported shell function (for example ps) would otherwise win over PATH.
ORIG_PATH="$PATH"
toolbin() {
  local dir="$1" d f n s skip; shift
  mkdir -p "$dir"
  local IFS=:
  for d in $ORIG_PATH; do
    [[ -d "$d" ]] || continue
    for f in "$d"/*; do
      [[ -f "$f" && -x "$f" ]] || continue
      n="${f##*/}"; skip=0
      for s in "$@"; do [[ "$n" == "$s" ]] && skip=1; done
      [[ $skip -eq 0 && ! -e "$dir/$n" ]] && ln -s "$f" "$dir/$n"
    done
  done
  return 0
}

APP="$WORK/live/FilmCraft.app"
make_app "$APP" 1.0.0
mkdir -p "$WORK/backups"

# Tree hash: stable across runs, changes with content, ignores nothing it should not.
h1="$(bash "$SCRIPT" tree-hash "$APP")"
check 'tree hash is deterministic' test "$h1" = "$(bash "$SCRIPT" tree-hash "$APP")"
printf 'changed\n' >> "$APP/Contents/Resources/asset.bin"
check 'tree hash changes with content' test "$h1" != "$(bash "$SCRIPT" tree-hash "$APP")"
printf 'asset\n' > "$APP/Contents/Resources/asset.bin"
check 'tree hash returns to original after restoring content' test "$h1" = "$(bash "$SCRIPT" tree-hash "$APP")"

# One file that cannot be hashed must fail the tree hash, not be recorded with an empty digest.
# This shim fails only for asset.bin's content, so the final digest over the listing still works.
HASH_BROKEN="$WORK/bin-hash-broken"
toolbin "$HASH_BROKEN" sha256sum shasum
cat > "$HASH_BROKEN/sha256sum" <<'SHIM'
#!/usr/bin/env python3
import hashlib, sys
data = sys.stdin.buffer.read()
if data == b"asset\n":
    sys.exit(1)
print(hashlib.sha256(data).hexdigest(), "-")
SHIM
chmod +x "$HASH_BROKEN/sha256sum"
expect_fail 'tree hash fails when one file cannot be hashed' 1 env -i PATH="$HASH_BROKEN" bash "$SCRIPT" tree-hash "$APP"

# Zip identity: the expected SHA must match exactly.
printf 'zip-bytes' > "$WORK/release.zip"
zsha="$(sha_file "$WORK/release.zip")"
check 'zip sha matches recorded value' bash "$SCRIPT" zip-sha "$WORK/release.zip" "$zsha"
expect_fail 'zip sha mismatch is rejected' 1 bash "$SCRIPT" zip-sha "$WORK/release.zip" "$(printf '0%.0s' {1..64})"
expect_fail 'malformed expected sha is a usage error' 2 bash "$SCRIPT" zip-sha "$WORK/release.zip" "NOT-HEX"

# Stock macOS has shasum but no sha256sum. With only shasum on PATH the helper must give the same
# answers. Where the host has no shasum, a shim delegating to sha256sum stands in for it.
SHASUM_BIN="$WORK/bin-shasum-only"
toolbin "$SHASUM_BIN" sha256sum
if [[ ! -e "$SHASUM_BIN/shasum" ]]; then
  # shellcheck disable=SC2016 # Preserve arguments for the generated shim.
  printf '#!/bin/sh\n[ "$1" = -a ] && shift 2\nexec %s "$@"\n' "$(command -v sha256sum)" > "$SHASUM_BIN/shasum"
  chmod +x "$SHASUM_BIN/shasum"
fi
check 'shasum-only PATH really lacks sha256sum' test ! -e "$SHASUM_BIN/sha256sum"
check 'tree hash works with only shasum on PATH' test "$h1" = "$(env -i PATH="$SHASUM_BIN" bash "$SCRIPT" tree-hash "$APP")"
check 'zip sha works with only shasum on PATH' env -i PATH="$SHASUM_BIN" bash "$SCRIPT" zip-sha "$WORK/release.zip" "$zsha"
expect_fail 'zip sha mismatch is rejected with only shasum on PATH' 1 env -i PATH="$SHASUM_BIN" bash "$SCRIPT" zip-sha "$WORK/release.zip" "$(printf '0%.0s' {1..64})"

# Bundle version comes from the bundle's own plist.
check 'bundle version matches expected' bash "$SCRIPT" plist-version "$APP" 1.0.0
expect_fail 'bundle version mismatch is rejected' 1 bash "$SCRIPT" plist-version "$APP" 9.9.9

# Signature gate fails closed off macOS.
if [[ "$(uname -s)" != Darwin ]]; then
  expect_fail 'signature gate is NOT RUN off macOS' 2 bash "$SCRIPT" signature "$APP"
fi

# Backup: copy matches, refuses to overwrite, records hash.
check 'backup copies with matching tree hash' bash "$SCRIPT" backup "$APP" "$WORK/backups"
check 'backup records its hash' test -s "$WORK/backups/FilmCraft.app.tree-sha256"
expect_fail 'backup refuses to overwrite an existing copy' 1 bash "$SCRIPT" backup "$APP" "$WORK/backups"

# Exclusion: a process running from inside the bundle blocks replacement; an idle bundle passes.
check 'exclude-check passes when nothing runs from the bundle' bash "$SCRIPT" exclude-check "$APP"
cp /bin/sleep "$APP/Contents/MacOS/sleeper"
if [[ "$(uname -s)" == Darwin ]]; then codesign --force --sign - "$APP/Contents/MacOS/sleeper"; fi
"$APP/Contents/MacOS/sleeper" 60 &
helper_pid=$!
PIDS+=("$helper_pid")
sleep 0.3
kill -0 "$helper_pid" || { echo "fixture helper failed to start" >&2; exit 1; }
expect_fail 'exclude-check blocks while a helper runs from the bundle' 3 bash "$SCRIPT" exclude-check "$APP"
# The same process must be found when the bundle is named by a relative path or through a symlink.
# shellcheck disable=SC2016 # Expanded by the inner bash.
expect_fail 'exclude-check blocks for a relative bundle path' 3 bash -c 'cd "$1" && exec bash "$2" exclude-check FilmCraft.app' _ "$WORK/live" "$SCRIPT"
ln -s "$WORK/live" "$WORK/linked"
expect_fail 'exclude-check blocks for a symlinked bundle path' 3 bash "$SCRIPT" exclude-check "$WORK/linked/FilmCraft.app"
kill "$helper_pid" 2>/dev/null || true
wait "$helper_pid" 2>/dev/null || true
rm -f "$APP/Contents/MacOS/sleeper"
expect_fail 'exclude-check refuses a missing bundle' 2 bash "$SCRIPT" exclude-check "$WORK/live/Missing.app"
check 'exclude-check passes again after the helper exits' bash "$SCRIPT" exclude-check "$APP"

# A ps that cannot list processes must not read as "nothing running": the check fails closed (exit 2).
PS_BROKEN="$WORK/bin-ps-broken"
toolbin "$PS_BROKEN" ps
printf '#!/bin/sh\nexit 1\n' > "$PS_BROKEN/ps"
chmod +x "$PS_BROKEN/ps"
expect_fail 'exclude-check fails closed when ps cannot list processes' 2 env -i PATH="$PS_BROKEN" bash "$SCRIPT" exclude-check "$APP"

# Rollback rehearsal: a new version replaces the live copy, then restore brings back the backup.
NEW="$WORK/staged/FilmCraft.app"
make_app "$NEW" 2.0.0
rm -rf "$APP"
cp -a "$NEW" "$APP"
check 'new version is in place before rollback' bash "$SCRIPT" plist-version "$APP" 2.0.0
check 'restore from backup' bash "$SCRIPT" restore "$WORK/backups/FilmCraft.app" "$APP"
check 'restored bundle matches the backed-up tree hash' test "$(bash "$SCRIPT" tree-hash "$APP")" = "$h1"
check 'restored bundle reports the prior version' bash "$SCRIPT" plist-version "$APP" 1.0.0
check 'replaced copy is kept aside' bash -c "ls -d '$WORK/live'/FilmCraft.app.replaced-* >/dev/null"

# Tampered backup is refused and the live bundle is left alone.
cp -a "$WORK/backups/FilmCraft.app" "$WORK/tampered.app"
printf 'evil\n' >> "$WORK/tampered.app/Contents/MacOS/filmcraft"
cp "$WORK/backups/FilmCraft.app.tree-sha256" "$WORK/tampered.app.tree-sha256"
before="$(bash "$SCRIPT" tree-hash "$APP")"
expect_fail 'tampered backup is refused' 1 bash "$SCRIPT" restore "$WORK/tampered.app" "$APP"
check 'live bundle untouched by refused restore' test "$before" = "$(bash "$SCRIPT" tree-hash "$APP")"

# A running helper blocks restore too.
cp /bin/sleep "$APP/Contents/MacOS/sleeper"
if [[ "$(uname -s)" == Darwin ]]; then codesign --force --sign - "$APP/Contents/MacOS/sleeper"; fi
"$APP/Contents/MacOS/sleeper" 60 &
helper_pid=$!
PIDS+=("$helper_pid")
sleep 0.3
kill -0 "$helper_pid" || { echo "fixture helper failed to start" >&2; exit 1; }
expect_fail 'restore refuses while a helper runs from the bundle' 3 bash "$SCRIPT" restore "$WORK/backups/FilmCraft.app" "$APP"
kill "$helper_pid" 2>/dev/null || true
wait "$helper_pid" 2>/dev/null || true

# With ps broken, restore must refuse and leave the live bundle exactly as it was.
before="$(bash "$SCRIPT" tree-hash "$APP")"
expect_fail 'restore fails closed when ps cannot list processes' 2 env -i PATH="$PS_BROKEN" bash "$SCRIPT" restore "$WORK/backups/FilmCraft.app" "$APP"
check 'live bundle untouched when ps fails during restore' test "$before" = "$(bash "$SCRIPT" tree-hash "$APP")"

echo "passed: $pass  failed: $fail"
[[ $fail -eq 0 ]]
