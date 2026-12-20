# A5 rehearsal 2 (prep, lane releaseant, 2026-12-20). PM runs; the lane pushes nothing.

Target R = thinkersjournal/releaseant-a5-test (PRIVATE, created by CireSnave in the Hub UI; the PM says when it exists).
NEVER touch thinkersjournal/synapse. No token needed: crane uses the Docker Desktop credential store.
Shell: Git Bash. Record for every step: command, exit status, stdout, stderr, verbatim. On anything unexpected: paste, stop, no retry loop.

    export CRANE="C:/Projects/.claude-hooks/tools-crane/crane.exe"   # 0.22.1 (check: $CRANE version -> 0.22.1)
    export R=thinkersjournal/releaseant-a5-test
    export W=C:/Projects/releaseant-scratch/a5-2 ; mkdir -p $W && cd $W
    export LOCAL=127.0.0.1:5056

## Gate 0 (before any push): is the repo the one CireSnave made, and private?
G0a  curl -s -o /dev/null -w "%{http_code}\n" https://hub.docker.com/v2/repositories/$R/
     expect 404 (anonymous cannot see a private repo). 200 = it is PUBLIC: STOP, tell CireSnave.
G0b  $CRANE ls $R ; echo "exit=$?"
     expect (empty new repo): exit 1 or empty output; the 2026-11-09 shape for an absent name was HTTP 404 then
     `MANIFEST_UNKNOWN`/`NAME_UNKNOWN`-class text. Record exactly. (An existing repo with no tags and an absent repo may read the same;
     the 2026-11-09 and 11-19 records show a5-1 missing later, so do not read an empty listing as proof of anything.)

## Step 1: build the fixture locally, no Hub (same as A4; two-platform index, layout dir)
    docker run -d --name a5-local -p 127.0.0.1:5056:5000 registry:2
    python - <<'PY'
    import tarfile, io
    for n,f,b in (("l1.tar","f.txt",b"hello-amd64"),("l2.tar","g.txt",b"hello-arm64")):
        with tarfile.open(n,"w") as t:
            i=tarfile.TarInfo(f); i.size=len(b); i.mode=0o644; t.addfile(i,io.BytesIO(b))
    PY
    $CRANE append -f l1.tar -t $LOCAL/stage/app:amd64
    $CRANE append -f l2.tar -t $LOCAL/stage/app:arm64
    $CRANE mutate --set-platform linux/amd64 -t $LOCAL/stage/app:amd64p $LOCAL/stage/app:amd64
    $CRANE mutate --set-platform linux/arm64 -t $LOCAL/stage/app:arm64p $LOCAL/stage/app:arm64
    $CRANE index append -t $LOCAL/stage/app:idx -m $LOCAL/stage/app:amd64p -m $LOCAL/stage/app:arm64p
    export D=$($CRANE digest $LOCAL/stage/app:idx) ; echo $D
    $CRANE pull --format oci $LOCAL/stage/app:idx layout
    docker rm -f a5-local
expect: each crane command exit 0; D is `sha256:` + 64 hex (the 2026-11-09 fixture was 639 bytes; the digest differs because
the layer timestamps may differ: record D, do not compare it to the old one); `layout/` holds oci-layout, index.json, blobs/sha256/*.
(Local registry only; a local `docker run` needs Docker Desktop's Linux engine up.)

## Step 2: reads on the empty repo (nothing pushed yet)
2a   $CRANE digest $R:no-such-tag ; echo exit=$?     expect exit 1, HEAD 404 then `MANIFEST_UNKNOWN: manifest unknown; unknown tag=no-such-tag`
2b   $CRANE digest thinkersjournal/releaseant-a5-does-not-exist:x ; echo exit=$?    expect the same MANIFEST_UNKNOWN shape (2026-11-09)
     CONFIRMS "absent repo reads as absent tag" if 2a and 2b print the same code; REFUTES it if 2b prints NAME_UNKNOWN or UNAUTHORIZED.

## Step 3: push by digest, no tag (the staging step)
3a   $CRANE push layout $R@$D ; echo exit=$?         expect exit 0, blobs then two child manifests then the index by digest
3b   $CRANE ls $R ; echo exit=$?                      expect no tags listed (2026-11-09: empty for an untagged index)
3c   $CRANE digest $R@$D                               expect exit 0, prints $D
3d   $CRANE manifest $R@$D | sha256sum                expect the first 64 hex = D without `sha256:`
     CONFIRMS "digest-only staging works and is invisible by name" (design 4.2 step 2) if 3a-3d match.

## Step 4: promote (tag last), read back
4a   $CRANE push layout $R:a5-2-1 ; echo exit=$?     expect exit 0, children `existing manifest`, `a5-2-1: digest: $D size: 639`-shape
4b   $CRANE digest $R:a5-2-1                           expect $D
4c   $CRANE ls $R                                      expect a5-2-1

## Step 5: tag mutability (re-measure; the old repo is gone or recreated)
5a   $CRANE tag $R@$D a5-2-2 ; echo exit=$?           expect exit 0 (a second tag of the same image)
5b   Hub UI, repository Settings: copy what the page shows for tag immutability (name, value, changeable on this plan?)
     CONFIRMS "tags are mutable on Hub" only if 5b says mutable AND a move succeeds. Move test (throwaway tag, same repo):
5c   $CRANE tag $R@$D a5-2-move ; $CRANE ls $R         then re-point it at the other image: needs a second digest, build one more
     layer file with Step 1 using other bytes (name it $D2) and push by digest: `$CRANE push layout2 $R@$D2`, then
     $CRANE tag $R@$D2 a5-2-move ; $CRANE digest $R:a5-2-move
     expect (2026-11-09): exit 0, no warning, tag now reads $D2. REFUTES "mutable" if it errors.

## Step 6: removal of the test tags (is it allowed at all?)
6a   $CRANE delete $R:a5-2-2 ; echo exit=$?
     UNKNOWN: Docker Hub may refuse a registry-API manifest delete (405 / UNSUPPORTED / DENIED) or delete by digest, which would also
     remove every tag that names it. Not predicted: record the exact text. If it refuses, delete tags in the Hub UI (CireSnave) or
     leave them; CireSnave deletes the whole repository at the end (his word, board 709).
6b   $CRANE ls $R ; $CRANE digest $R@$D               record what remains. (Do NOT delete by digest `$R@$D` unless the PM wants the
     image gone: it removes all tags of it.)

## Step 7: the lane's code path against Hub (old step 11): NOT in this rehearsal
The PM declined it on 2026-11-19 (`tests/crane_runner.rs` gets no Hub option). Unchanged unless the PM says otherwise; then the lane
builds a runner test reading $CRANE_TARGET and the PM supplies the login. Nothing here asks for it.

## Do NOT
Provoke a rate limit; push a large layer; push to any repository but R; use `docker push` of other images; keep any token in a file.
Result to send back: one raw file (commands + outputs). The lane then writes the dated section of docs/ARTIFACT-MEASUREMENTS.md
from that file only, results-style (what each command printed and exited with), and clears the matching UNVERIFIED marks.
