"""Stand-in for $CARGO for C9 item 3 (docs/C9-RUNBOOK.md, section (a2)): runs the real cargo and, on
`cargo publish`, KILLS that cargo DELAY_MS after it prints `Uploading` (the line before the request goes out),
so cargo never prints `Uploaded`. It then writes a marker and never returns (until the caller kills it).

The upload is real and so is the kill; the registry may or may not have accepted the crate by then, and both
outcomes are what is being measured. Only the one cargo child this wrapper started is killed, by its own handle.
Needs REAL_CARGO (full path of cargo) and HOLD_MARKER (a path that does not exist yet).
Optional: KILL_DELAY_MS (default 300), HOLD_SECS (default 600).
"""

import os
import subprocess
import sys
import time


def main():
    args = [os.environ["REAL_CARGO"], *sys.argv[1:]]
    marker = os.environ["HOLD_MARKER"]
    if sys.argv[1:2] != ["publish"] or os.path.exists(marker):
        return subprocess.call(args)
    delay = float(os.environ.get("KILL_DELAY_MS", "300")) / 1000
    child = subprocess.Popen(args, stderr=subprocess.PIPE)
    for line in child.stderr:
        sys.stderr.buffer.write(line)
        sys.stderr.buffer.flush()
        words = line.split()
        if words[:1] == [b"Uploaded"]:
            # Too late: the upload finished first. Say so; the script records it and the run is not a hit.
            with open(marker, "w", encoding="utf-8") as f:
                f.write(time.strftime("%Y-%m-%dT%H:%M:%SZ ", time.gmtime()) + "TOO-LATE " + line.decode("utf-8", "replace"))
            time.sleep(float(os.environ.get("HOLD_SECS", "600")))
            break
        if words[:1] == [b"Uploading"]:
            time.sleep(delay)
            if child.poll() is None:
                child.kill()
                state = "KILLED-BEFORE-UPLOADED"
            else:
                state = "TOO-LATE cargo had already exited"
            with open(marker, "w", encoding="utf-8") as f:
                f.write(time.strftime("%Y-%m-%dT%H:%M:%SZ ", time.gmtime()) + f"{state} after {delay:.3f}s: {line.decode('utf-8', 'replace')}")
            time.sleep(float(os.environ.get("HOLD_SECS", "600")))
            break
    return child.wait()


if __name__ == "__main__":
    sys.exit(main())
