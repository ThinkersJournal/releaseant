"""Poll the sparse index until each rehearsal crate lists VERSION; print when it was first seen.

Reads only. Usage: python -I index-watch.py VERSION STOPFILE
Stops when all three are seen, when STOPFILE appears, or after 30 minutes.
"""

import json
import os
import sys
import time
import urllib.request

NAMES = [f"releaseant-rehearsal-{s}" for s in ("core", "mid", "top")]
HEADERS = ("age", "x-cache", "last-modified", "etag", "date")


def now():
    t = time.time()
    return time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(t)) + f".{int(t % 1 * 1000):03d}Z"


def main():
    version, stop = sys.argv[1], sys.argv[2]
    left, last, end = list(NAMES), {}, time.time() + 1800
    while left and time.time() < end and not os.path.exists(stop):
        for name in list(left):
            url = f"https://index.crates.io/re/le/{name}"
            req = urllib.request.Request(url, headers={"User-Agent": "releaseant-index-watch"})
            try:
                with urllib.request.urlopen(req, timeout=20) as r:
                    lines = r.read().decode().splitlines()
                    heads = {h: r.headers.get(h) for h in HEADERS}
            except OSError as e:
                print(f"{now()} {name} ERROR {e!r}", flush=True)
                continue
            found = [json.loads(x) for x in lines if x]
            found = [x for x in found if x["vers"] == version]
            if found:
                print(f"{now()} {name} {version} FIRST-SEEN pubtime={found[0].get('pubtime')} {heads}", flush=True)
                left.remove(name)
            elif name not in last:
                print(f"{now()} {name} {version} absent (control: {len(lines)} versions listed) {heads}", flush=True)
            last[name] = now()
            if found:
                continue
        time.sleep(1)
    for name in left:
        print(f"{now()} {name} {version} NEVER SEEN, last look {last.get(name)}", flush=True)


if __name__ == "__main__":
    main()
