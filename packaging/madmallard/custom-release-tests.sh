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

# Zip identity: the expected SHA must match exactly.
printf 'zip-bytes' > "$WORK/release.zip"
zsha="$(sha256sum "$WORK/release.zip" | cut -d' ' -f1)"
check 'zip sha matches recorded value' bash "$SCRIPT" zip-sha "$WORK/release.zip" "$zsha"
expect_fail 'zip sha mismatch is rejected' 1 bash "$SCRIPT" zip-sha "$WORK/release.zip" "$(printf '0%.0s' {1..64})"
expect_fail 'malformed expected sha is a usage error' 2 bash "$SCRIPT" zip-sha "$WORK/release.zip" "NOT-HEX"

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
kill "$helper_pid" 2>/dev/null || true
wait "$helper_pid" 2>/dev/null || true
rm -f "$APP/Contents/MacOS/sleeper"
check 'exclude-check passes again after the helper exits' bash "$SCRIPT" exclude-check "$APP"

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

echo "passed: $pass  failed: $fail"
[[ $fail -eq 0 ]]
