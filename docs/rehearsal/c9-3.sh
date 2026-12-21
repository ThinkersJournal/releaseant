#!/usr/bin/env bash
# ROADMAP C9 item 3: a kill BEFORE cargo prints `Uploaded`, on the real registry. Run by the PM only (PM approval
# 2026-12-20). See docs/C9-RUNBOOK.md section (a2). Touches ONLY releaseant-rehearsal-core 0.0.5 (a throwaway crate,
# owner ciresnave; the same kind of crate as the 2026-12-07 run). No other crate is published, no yank here.
#
# DRY RUN BY DEFAULT: without C9_EXECUTE=1 it prints every command and runs nothing.
#   bash docs/rehearsal/c9-3.sh                      # prints the plan
#   C9_EXECUTE=1 RELEASEANT_BIN=/c/path/releaseant.exe bash docs/rehearsal/c9-3.sh 2>&1 | tee c9-3-all.txt
# The script never reads, prints or sets a token: cargo finds the credentials itself.
set -u

BIN="${RELEASEANT_BIN:-releaseant}"
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="${REHEARSAL_REPO:-/c/Projects/releaseant-rehearsal}"
OUT="${REHEARSAL_OUT:-$PWD/c9-3-out}"
SHA=51a0f4c41cce377d09d9edb056fa17144d02f1c6
CRATE=releaseant-rehearsal-core
VERSION=0.0.5
LEDGER="$OUT/ledger.jsonl"
ONLY=(--only "$CRATE")

say() { echo; echo "=== $(date -u +%Y-%m-%dT%H:%M:%SZ) $*"; }
publish() { "$BIN" publish --repo "$(cygpath -m "$REPO")" --sha "$SHA" "${ONLY[@]}" --execute --allow-not-tip --ledger "$(cygpath -m "$LEDGER")"; }

if [ "${C9_EXECUTE:-0}" != 1 ]; then
  cat <<EOF
DRY RUN (set C9_EXECUTE=1 to run). It would, in order:
 0. $BIN readback --repo $REPO --sha $SHA                         (index GET; expect $CRATE ABSENT; mid and top UNKNOWN: 0.0.4 on the index but yanked)
 1. CARGO=docs/rehearsal/kill-before-uploaded.cmd $BIN publish --repo $REPO --sha $SHA --only $CRATE --execute --allow-not-tip --ledger $LEDGER
    -> ONE real 'cargo publish' of $CRATE $VERSION to crates.io. The wrapper kills that cargo KILL_DELAY_MS (300) after it prints
       'Uploading', so cargo never prints 'Uploaded'; the script then kills the releaseant process tree (taskkill //F //T on the
       one background PID it started). The request may or may not have reached the registry: both are recorded.
 2. readback at +0s, +5s, +30s (index GETs)                        (core present or ABSENT, timed)
 3. $BIN publish ... (same command, real cargo)                    (resume: 'already published' if it landed, else uploaded now)
 4. readback; ledger dump. No yank: the PM yanks $VERSION afterwards (docs/C9-RUNBOOK.md, Yank).
Expected outcomes: (A) core ABSENT after the kill, the resume uploads it ('published and read back', exit 0);
 (B) core present after the kill, the resume classifies 'already-published', exit 0 (bytes not compared);
 (C) anything else (a refusal, a 'held' stop, a cargo error text): keep it verbatim, the script stops.
EOF
  exit 0
fi

[ -x "$BIN" ] || { echo "not executable: $BIN"; exit 2; }
git -C "$REPO" cat-file -e "$SHA^{commit}" || { echo "commit $SHA is not in $REPO"; exit 2; }
[ "$(git -C "$REPO" show "$SHA:core/Cargo.toml" | grep -c "^version = \"$VERSION\"")" = 1 ] || { echo "commit does not set core to $VERSION"; exit 2; }
[ ! -e "$OUT" ] || { echo "$OUT exists: use a fresh REHEARSAL_OUT"; exit 2; }
mkdir -p "$OUT"

say versions; "$BIN" --version; cargo --version; python --version

say "0. readback (expect core ABSENT)"
"$BIN" readback --repo "$REPO" --sha "$SHA" | tee "$OUT/readback0.txt"
[ "$(grep -c ABSENT "$OUT/readback0.txt")" = 1 ] && grep ABSENT "$OUT/readback0.txt" | grep -q "$CRATE" || { echo "STOP: not exactly core absent"; exit 2; }

say "1. publish $CRATE $VERSION, kill cargo before it prints Uploaded"
export REAL_CARGO="$(cygpath -w "$(command -v cargo)")"
export HOLD_MARKER="$(cygpath -m "$OUT/kill.marker")"
CARGO="$(cygpath -w "$HERE/kill-before-uploaded.cmd")" publish >"$OUT/runA.log" 2>&1 &
PID=$!
WINPID=$(cat "/proc/$PID/winpid" 2>/dev/null || true)
hit=no
for _ in $(seq 1 9000); do
  if [ -e "$OUT/kill.marker" ]; then
    if [ -n "$WINPID" ]; then taskkill //F //T //PID "$WINPID"; else kill -9 "$PID"; fi
    hit=yes; break
  fi
  kill -0 "$PID" 2>/dev/null || break
  sleep 0.05
done
wait "$PID" 2>/dev/null
cat "$OUT/kill.marker" 2>/dev/null; cat "$OUT/runA.log"
echo "marker seen: $hit"
cp "$LEDGER" "$OUT/ledger-after-kill.jsonl" 2>/dev/null; cat "$LEDGER" 2>/dev/null
if [ "$hit" != yes ] || grep -q "TOO-LATE" "$OUT/kill.marker"; then
  echo "STOP: the kill was not before 'Uploaded' (TOO-LATE or no marker). Read runA.log and the index by hand before any rerun: a rerun of this script is refused (the version may now exist)."
  exit 2
fi

say "2. readback after the kill: +0s, +5s, +30s"
for wait in 0 5 25; do
  sleep "$wait"; echo "-- $(date -u +%H:%M:%S)"; "$BIN" readback --repo "$REPO" --sha "$SHA" | tee -a "$OUT/readback-after-kill.txt"
done

say "3. resume with the real cargo"
publish 2>&1 | tee "$OUT/runB.log"; echo "exit ${PIPESTATUS[0]}"

say "4. final readback and ledger"
"$BIN" readback --repo "$REPO" --sha "$SHA"; echo "exit $?"
cat "$LEDGER"
say "done. Nothing is yanked: docs/C9-RUNBOOK.md, section Yank, for $CRATE $VERSION only. Files in $OUT."
