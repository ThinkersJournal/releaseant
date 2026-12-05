"""Stand-in for $CARGO that runs the real cargo and, on `cargo publish`, STOPS releaseant's view of it
right after cargo prints `Uploaded`: it writes a marker file and then never returns (until killed).

Nothing is faked: the upload is real. The caller kills releaseant's process tree when the marker
appears, which is the kill between upload and read-back (docs/C9-RUNBOOK.md).
Needs REAL_CARGO (full path of cargo) and HOLD_MARKER (a path that does not exist yet).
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
    child = subprocess.Popen(args, stderr=subprocess.PIPE)
    for line in child.stderr:
        sys.stderr.buffer.write(line)
        sys.stderr.buffer.flush()
        if line.split()[:1] == [b"Uploaded"]:
            with open(marker, "w", encoding="utf-8") as f:
                f.write(time.strftime("%Y-%m-%dT%H:%M:%SZ ", time.gmtime()))
                f.write(line.decode("utf-8", "replace"))
            time.sleep(float(os.environ.get("HOLD_SECS", "600")))
            break
    for line in child.stderr:
        sys.stderr.buffer.write(line)
    return child.wait()


if __name__ == "__main__":
    sys.exit(main())
