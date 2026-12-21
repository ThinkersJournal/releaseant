# ReleaseAnt reference

## Exit statuses

| Status | Meaning |
|---|---|
| 0 | The command did what it was asked (for a dry run: it would). `--help` and `--version` too. |
| 1 | The command ran and something is not as wanted: a crate not published, held or failed; a verification failure; `readback` found a crate absent or unknown; `plan --check-externals` found a missing external. |
| 2 | An error before or around the run: bad arguments, a bad SHA, refused metadata, a locked or corrupt ledger, a changed plan, an unreadable repository. |
| 3 | `--require-green`: CI is red. `cite-update`: it refused to run (the served version is not on `--old`, no crate is at `--new`, or the tree could not be read). |
| 4 | `--require-green`: CI gave no answer in time. `--check-names` or `--check-rust-version`: refused. |

## The ledger

A UTF-8 file of one JSON object per line, appended and synced before the action it announces. Default:
`<repo>/.releaseant/ledger.jsonl`. It records what ReleaseAnt did; whether a crate is published is the registry's answer.

| Field | Content |
|---|---|
| `ts` | UTC time as text |
| `run` | run identifier |
| `sha` | the full 40-hex commit |
| `crate` | crate name (an artifact event: the artifact's name); absent for a run-wide event |
| `version` | crate version; absent when none applies |
| `event` | one of the names below |
| `detail` | free text (reason, class, plan fingerprint, hash); may be empty |

Events: `planned`, `verified`, `exception`, `upload_started`, `upload_finished`, `classified`, `visible`, `missing`,
`waiting`, `skipped`, `finished`, `yanked`, `tagged`, `phase`, `artifact_verified`, `artifact_upload_started`,
`artifact_upload_finished`, `artifact_visible`, `artifact_held`, `artifact_failed`, `artifact_promoted`.

A last line without a newline is an interrupted write and is dropped when the ledger is next opened. Any other line that
does not parse stops the command; nothing is skipped silently.

### What stays compatible

- A newer release reads the ledgers an older one wrote. Event names and fields are not renamed or removed, and a field
  added later is optional. A change that breaks this is a breaking release (before 1.0, the second number) and is named
  in `CHANGELOG.md`.
- The reverse is not promised: an older release stops on an event name it does not know. Unknown fields are ignored.
- The text in `detail` is for people. Its wording can change in any release.
- A run is refused if the ledger holds a different plan for the same commit, whichever release wrote it.

## Test seams

The tool runs `cargo`, `gh` and `crane` as programs, and reads the public crates index. Each can be pointed at a stand-in, which is how the offline tests exercise a whole release:

- `$CARGO`, `$GH` and `$CRANE` name the program to run instead of `cargo`, `gh` and `crane`.
- `$RELEASEANT_INDEX_URL` replaces `https://index.crates.io`, and only for `http://127.0.0.1:<port>` or `http://localhost:<port>` (optionally followed by a path). Any other value is ignored and the public index is used. A run that uses the override prints one `note:` line on stderr saying so.

## Upgrading

Finish or abandon a half-done release with the release that started it, if you can. Do not go back to an older one on
the same ledger. Read the `CHANGELOG.md` entries marked **BREAKING** between your version and the new one.

- **To 0.1.0:** the minimum Rust is 1.89. `publish` and `yank` lock `<ledger>.lock`; a second run on the same ledger exits 2.
  Library users: new `ledger::LedgerError::Locked`, and take `ledger::LedgerLock` before `Ledger::open`.
