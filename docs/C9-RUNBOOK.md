# C9 runbook: measurements on the real registry

Ruling (PM, 2026-12-04): **go, as a PM-run rehearsal** on the existing crates `releaseant-rehearsal-core`, `-mid`,
`-top`. New versions only, no new names. The PM runs it with the PM's credentials; the lane never touches a token.
Every rehearsal version is yanked after its measurement. No tool fakes a failure. Anything that does not occur stays
**UNMEASURED**.

## What is published

One version of each: **0.0.4** (the next patch; the index listed 0.0.0 to 0.0.3 on 2026-12-04). Three uploads, which
cannot be deleted. All three measurements use this one set.

Source: `C:\Projects\releaseant-rehearsal` (local, no `origin`), commit `0abd846db1aad220a206c13fce15ff163fc7c959`.

## Before

- A releaseant built from a `main` that contains this file: `cargo build --release`. An older binary cannot yank
  `core` afterwards (see Yank).
- `python` on `PATH`, Git Bash, cargo able to find the PM's credentials. The script does not read or set a token.
- Run from a checkout of that `main`:

```bash
C9_SHA=0abd846db1aad220a206c13fce15ff163fc7c959 \
RELEASEANT_BIN=/c/path/to/releaseant.exe \
bash docs/rehearsal/c9.sh 2>&1 | tee c9-all.txt
```

Return `c9-all.txt` and the whole `c9-out/` directory.

## (a) Kill between upload and read-back

**How the kill is timed.** `CARGO` points at `docs/rehearsal/hold-after-upload.cmd`, which runs the real
`cargo publish`. The signal is cargo's own status line whose first word is `Uploaded`. On it the wrapper writes
`uploaded.marker` and stops returning, so releaseant is still inside the upload; the script then kills releaseant's
process tree (`taskkill /F /T`). The upload is real; only the moment of the kill is chosen.

**Scope of the kill:** `taskkill /F /T /PID` is given the Windows PID of the one background subshell the script itself
started (read from `/proc/$!/winpid`), so only that process and its descendants die; nothing is matched by image name.
The wrapper is `hold-after-upload.cmd`, which only starts `hold-after-upload.py`: read that file too.

Rehearsed offline on 2026-12-04 with a stand-in cargo that sends nothing (empty `CARGO_HOME`, no token variables):
the marker appeared, the tree was killed, and the ledger ended at `upload_started`.

| step | expected | how to read a difference |
|---|---|---|
| 0 readback | `ABSENT` x3 | anything else: the script stops before any upload |
| 1 | `killed after Uploaded: yes`; the ledger's last event is `upload_started` for `core`, with no `upload_finished` and no `visible` | `no`: no `Uploaded` line was seen; read `runA.log`. The script stops; check the index by hand before running anything again |
| 2 readback | `core` present or `ABSENT`; `mid`, `top` `ABSENT` | `core` `ABSENT` here is lag, see (b) |
| 3 resume | `core`: `already published` (ledger `classified: already-published`); `mid`, `top`: `published and read back`; exit 0 | `core` uploaded again and answered "already exists": the index had not shown it yet. Keep cargo's text. A `held` stop would be a defect |
| 4 readback | present x3, 64-hex checksums | |

On the `already-published` path releaseant does **not** compare checksums: record that `core`'s bytes were not compared.

## (a2) Kill before cargo prints `Uploaded` (PM approval 2026-12-20)

Same kind of throwaway crate, one crate and one version: `releaseant-rehearsal-core` **0.0.5** (owner `ciresnave`),
source commit `51a0f4c41cce377d09d9edb056fa17144d02f1c6` in the local rehearsal repo (core 0.0.5; `mid` takes core 0.0.4
or 0.0.5 so the plan is accepted). `docs/rehearsal/c9-3.sh` (a dry run unless `C9_EXECUTE=1`) publishes with
`--only releaseant-rehearsal-core`; `docs/rehearsal/kill-before-uploaded.py` stands in for `$CARGO`, runs the real cargo
and kills that one cargo 300 ms after it prints `Uploading`; the script then kills the releaseant tree by its own PID.
Whether the request reached the registry before the kill is what is measured; both answers are recorded. The PM runs it;
the lane publishes nothing. The result is `docs/R5-LIVE.md` section 15 (d). Afterwards 0.0.5 of core only is yanked.

## (b) Lagging index

`index-watch.py` asks the sparse index for each crate about once a second from before the first upload, and prints
the first time it lists 0.0.4, with the index's `pubtime` and the response's `age`, `x-cache`, `last-modified`,
`etag` and `date`.

**Reading it.** The lag is `FIRST-SEEN` minus `pubtime` (`pubtime` is whole seconds; the two clocks are different
machines, so compare also with the response's `date`). Compare with the ledger: `upload_started` to `visible` for
`mid` and `top`, and for `core` with the step-2 readback. It is the lag seen **from this box, through the CDN edge it
reaches**, not the registry's lag in general. The watcher's own requests can put a copy in that edge's cache (on
2026-12-04 an unchanged entry answered `x-cache: HIT`, `age: 216`), so say the watcher was running.

A lag counts as **observed** only if releaseant or cargo had to wait, or a lookup answered `ABSENT` after `Uploaded`.
Otherwise it stays UNMEASURED and the first-seen times are recorded as they are. releaseant itself waits up to 30
polls 10 s apart.

## (c) A real transient failure

It cannot be ordered. Three updates of existing crates are far inside the burst seen so far (at least 46 uploads in
the 2026-11-02 baracuda run), so a 429 is not expected. The script does not drop the network: this box is shared, and
a drop would hit every lane. If a 429 or a network error happens by itself in step 1 or 3, keep the verbatim text and
the `classified` / `waiting` ledger events. Otherwise (c) stays **UNMEASURED**.

## Yank

After the output is saved. Each command is a dry run without `--execute`.

```bash
for c in core mid top; do
  "$RELEASEANT_BIN" yank releaseant-rehearsal-$c 0.0.4 \
    --reason "other:C9 rehearsal version, published only to measure releaseant on the registry" \
    --ledger c9-out/ledger.jsonl --execute
done
```

`core` has no `visible` event (it was killed first); `yank` accepts it from the `upload_started` and
`already-published` events at the same commit. Writing this runbook found that it refused such a version before.
Confirm with the index: `yanked: true` x3.

If the script stopped early, yank by hand (`cargo yank --version 0.0.4 <name>`) whatever the index shows as 0.0.4.

## After

The lane records the wording and timings in a dated section of `docs/R5-LIVE.md`, adds any new real text to
`tests/fixtures/` with its origin, and labels what did not occur UNMEASURED.
