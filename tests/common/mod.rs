//! Shared by the artifact tests: a fake `gh` (Python, driven through `$GH`).

use std::fs;
use std::path::Path;

/// A stand-in for the pieces of `gh api` that `GhForge` uses, keeping one release in `state.json`
/// and each uploaded file in `files/<id>`. It answers only what the forge asks and fails loudly
/// on anything else, so an unexpected call is a test failure and never a silent success.
pub const FAKE_GH_PY: &str = r#"
import json, os, sys
d = os.environ["FAKE_GH_DIR"]
sp = os.path.join(d, "state.json")
st = json.load(open(sp)) if os.path.exists(sp) else {"releases": [], "next": 1}
a = sys.argv[1:]
open(os.path.join(d, "calls.txt"), "a").write(" ".join(a) + "\n")
def save():
    json.dump(st, open(sp, "w"))
def out(v):
    sys.stdout.write(json.dumps(v)); sys.stdout.flush()
if a[:1] != ["api"]:
    sys.stderr.write("fake gh: unexpected " + repr(a)); sys.exit(2)
path = next(x for x in a[1:] if x.startswith("repos/") or x.startswith("https://"))
if "--paginate" in a:
    out(st["releases"]); sys.exit(0)
if "POST" in a and "/assets?name=" in path:
    rid = int(path.split("/releases/")[1].split("/")[0])
    name = path.split("name=")[1]
    data = open(a[a.index("--input") + 1], "rb").read()
    aid = st["next"]; st["next"] += 1
    os.makedirs(os.path.join(d, "files"), exist_ok=True)
    open(os.path.join(d, "files", str(aid)), "wb").write(data)
    rel = next(r for r in st["releases"] if r["id"] == rid)
    rel["assets"].append({"id": aid, "name": name, "size": len(data), "state": "uploaded"})
    save(); out({"name": name}); sys.exit(0)
if "PATCH" in a and "/releases/" in path:
    rid = int(path.rsplit("/", 1)[1])
    rel = next(r for r in st["releases"] if r["id"] == rid)
    rel["draft"] = False
    save(); out(rel); sys.exit(0)
if "POST" in a and path.endswith("/releases"):
    rid = st["next"]; st["next"] += 1
    tag = next(x for x in a if x.startswith("tag_name=")).split("=", 1)[1]
    st["releases"].append({"id": rid, "tag_name": tag, "draft": True, "assets": []})
    save(); out({"id": rid}); sys.exit(0)
if "/releases/assets/" in path:
    aid = path.rsplit("/", 1)[1]
    sys.stdout.buffer.write(open(os.path.join(d, "files", aid), "rb").read()); sys.exit(0)
if "/releases/" in path:
    rid = int(path.rsplit("/", 1)[1])
    out(next(r for r in st["releases"] if r["id"] == rid)); sys.exit(0)
sys.stderr.write("fake gh: unexpected " + repr(a)); sys.exit(2)
"#;

pub fn fake_gh(dir: &Path) -> std::path::PathBuf {
    let py = dir.join("fake_gh.py");
    fs::write(&py, FAKE_GH_PY).unwrap();
    #[cfg(windows)]
    let (path, body) = (
        dir.join("fake-gh.cmd"),
        format!("@echo off\r\npython \"{}\" %*\r\n", py.display()),
    );
    #[cfg(not(windows))]
    let (path, body) = (
        dir.join("fake-gh.sh"),
        format!("#!/bin/sh\nexec python3 '{}' \"$@\"\n", py.display()),
    );
    fs::write(&path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}
