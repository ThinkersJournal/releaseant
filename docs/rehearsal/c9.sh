#!/usr/bin/env bash
# ROADMAP C9, real-registry measurements. Run by the PM only. See docs/C9-RUNBOOK.md.
# PUBLISHES releaseant-rehearsal-core, -mid, -top 0.0.4 to crates.io (irreversible), then stops
# before any yank. It never reads, prints or sets a token: cargo finds the credentials itself.
#
# Usage:  RELEASEANT_BIN=/c/path/releaseant.exe bash docs/rehearsal/c9.sh 2>&1 | tee c9-all.txt
set -u

BIN="${RELEASEANT_BIN:?set RELEASEANT_BIN to a releaseant built from a main that has this runbook}"
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="${REHEARSAL_REPO:-/c/Projects/releaseant-rehearsal}"
OUT="${REHEARSAL_OUT:-$PWD/c9-out}"
SHA="${C9_SHA:?set C9_SHA to the 0.0.4 commit named in docs/C9-RUNBOOK.md}"
VERSION=0.0.4
LEDGER="$OUT/ledger.jsonl"

say() { echo; echo "=== $(date -u +%Y-%m-%dT%H:%M:%SZ) $*"; }
stop() { echo "STOP: $*"; touch "$OUT/stop-watch"; exit 2; }
publish() { "$BIN" publish --repo "$(cygpath -m "$REPO")" --sha "$SHA" --execute --allow-not-tip --ledger "$(cygpath -m "$LEDGER")"; }

[ -x "$BIN" ] || { echo "not executable: $BIN"; exit 2; }
git -C "$REPO" cat-file -e "$SHA^{commit}" || { echo "commit $SHA is not in $REPO"; exit 2; }
[ ! -e "$OUT" ] || { echo "$OUT exists: use a fresh REHEARSAL_OUT"; exit 2; }
mkdir -p "$OUT"

say versions; "$BIN" --version; cargo --version; python --version

say "0. readback (expect ABSENT x3, exit 1)"
"$BIN" readback --repo "$REPO" --sha "$SHA" | tee "$OUT/readback0.txt"
[ "$(grep -c ABSENT "$OUT/readback0.txt")" = 3 ] || stop "$VERSION is not absent x3"

python -I "$HERE/index-watch.py" "$VERSION" "$(cygpath -m "$OUT/stop-watch")" >"$OUT/index-watch.txt" 2>&1 &
WATCH=$!

say "1. (a) publish, kill between upload and read-back"
export REAL_CARGO="$(cygpath -w "$(command -v cargo)")"
export HOLD_MARKER="$(cygpath -m "$OUT/uploaded.marker")"
CARGO="$(cygpath -w "$HERE/hold-after-upload.cmd")" publish >"$OUT/runA.log" 2>&1 &
PID=$!
WINPID=$(cat "/proc/$PID/winpid" 2>/dev/null || true)
killed=no
# The kill is by PID only (our own subshell, $!, and its descendants), never by image name.
for _ in $(seq 1 9000); do
  if [ -e "$OUT/uploaded.marker" ]; then
    if [ -n "$WINPID" ]; then taskkill //F //T //PID "$WINPID"; else kill -9 "$PID"; fi
    killed=yes; break
  fi
  kill -0 "$PID" 2>/dev/null || break
  sleep 0.2
done
wait "$PID" 2>/dev/null
echo "killed after Uploaded: $killed"
cat "$OUT/uploaded.marker" "$OUT/runA.log"
cp "$LEDGER" "$OUT/ledger-after-kill.jsonl"; cat "$LEDGER"
[ "$killed" = yes ] || stop "the kill did not happen; nothing more is uploaded by this script"

say "2. readback right after the kill"
"$BIN" readback --repo "$REPO" --sha "$SHA"; echo "exit $?"

say "3. resume with the real cargo (b: watch for lag; c: keep any error verbatim)"
publish 2>&1 | tee "$OUT/runB.log"; echo "exit ${PIPESTATUS[0]}"

say "4. final readback (expect present x3)"
"$BIN" readback --repo "$REPO" --sha "$SHA"; echo "exit $?"

say "5. index watch (waits for it to see all three)"
wait "$WATCH"; cat "$OUT/index-watch.txt"

say "6. ledger, whole"; cat "$LEDGER"
say "done. Nothing is yanked yet: docs/C9-RUNBOOK.md, section Yank. Files in $OUT."
