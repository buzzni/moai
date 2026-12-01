#!/usr/bin/env python3
"""Sync the pinned upstream pstack copy under vendor/cursor-plugins/.

    python3 scripts/sync-pstack.py [<commit> | --latest] [--check [--offline]]
    python3 scripts/sync-pstack.py --self-test

What it writes (moai-usre.zg3):

  vendor/cursor-plugins/PIN            three lines: repo, commit, date
  vendor/cursor-plugins/MANIFEST.tsv   one row per upstream file we take, in
                                       tree-path order: path, upstream, bytes,
                                       sha256, mode, where
  vendor/cursor-plugins/<tree path>    every file whose `where` is `embed`,
                                       byte for byte as upstream's blob

The tree is what a person who installs pstack for Claude Code gets, so its body
is upstream's `harness/pstack/claude-code/**` placed at `pstack/`, plus the
parts that tree leaves out (`automations`, `assets`, `.cursor-plugin`,
`.gitignore`), plus cursor-team-kit's LICENSE and the three skills the router
names. `where` splits the rows: `embed` files are committed (a later member
bakes them into the binary), `cache` files only get a row here and are fetched
from the pinned commit on first use (statechart's scripts, pictures, anything
over 256 KiB). Paths in the tree equal paths in the unpacked cache.

The copy is upstream's bytes: no line-end or mode changes. `.gitattributes`
marks the directory `-text` so git does not touch them either. The script
rewrites the whole directory every time; a hand edit does not survive. Only
the standard library and `git` are used. It needs the network, so `cargo test`
never runs it. Nothing runs it on a timer.

Exit codes: 0 fine / no difference, 1 `--check` found a difference, 2 the run
stopped (bad path, budget, missing piece, git failure).
"""

import argparse
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tempfile

REPO = "https://github.com/cursor/plugins"
DEFAULT_BRANCH = "main"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VENDOR = os.path.join(ROOT, "vendor", "cursor-plugins")

# --- what we take -------------------------------------------------------------
#
# (upstream directory or file, tree-path prefix it becomes). A directory ends in
# "/". The first row is pstack's Claude Code tree; the rest are what that tree
# leaves out and the router's three outside skills.
SOURCES = [
    ("harness/pstack/claude-code/", "pstack/"),
    ("pstack/automations/", "pstack/automations/"),
    ("pstack/assets/", "pstack/assets/"),
    ("pstack/.cursor-plugin/", "pstack/.cursor-plugin/"),
    ("pstack/.gitignore", "pstack/.gitignore"),
    ("cursor-team-kit/LICENSE", "cursor-team-kit/LICENSE"),
    ("cursor-team-kit/skills/deslop/", "cursor-team-kit/skills/deslop/"),
    ("cursor-team-kit/skills/control-cli/", "cursor-team-kit/skills/control-cli/"),
    ("cursor-team-kit/skills/control-ui/", "cursor-team-kit/skills/control-ui/"),
]

# --- embed or cache -----------------------------------------------------------
#
# The one table. A file is `cache` when any of these holds; everything else is
# `embed`.
CACHE_PREFIXES = ["pstack/skills/statechart/scripts/"]
CACHE_SUFFIXES = (".png", ".jpg", ".jpeg", ".gif", ".webp")
CACHE_ABOVE_BYTES = 256 * 1024

# The embed bytes stop the run above this: the classification needs a new look.
EMBED_LIMIT = 1024 * 1024

# What must stand as `embed` (a glob per line; `*` stays inside one path part).
# A line matching nothing, or matching a cache file, fails the run.
REQUIRED_EMBED = [
    "pstack/skills/poteto-mode/SKILL.md",
    "pstack/skills/poteto-mode/worker.md",
    "pstack/skills/poteto-mode/playbooks/*.md",
    "pstack/skills/poteto-mode/references/bugbot-triage.md",
    "pstack/skills/principle-*/SKILL.md",
    "pstack/agents/*.md",
    "pstack/docs/harness/claude-code.md",
    "pstack/LICENSE",
    "cursor-team-kit/LICENSE",
    "cursor-team-kit/skills/deslop/SKILL.md",
    "cursor-team-kit/skills/control-cli/SKILL.md",
    "cursor-team-kit/skills/control-ui/SKILL.md",
    "pstack/automations/*",  # `*` here is any depth, see matches()
]

ROUTER = "pstack/skills/poteto-mode/SKILL.md"
MANIFEST_HEAD = "path\tupstream\tbytes\tsha256\tmode\twhere"

WINDOWS_RESERVED = {"CON", "PRN", "AUX", "NUL"} | {f"COM{i}" for i in range(1, 10)} | {
    f"LPT{i}" for i in range(1, 10)
}


class Stop(Exception):
    """The run cannot go on (exit 2)."""


# --- path check ---------------------------------------------------------------


def path_problem(p):
    """Why a tree path is not safe on every platform, or None."""
    if not p:
        return "empty path"
    if "\\" in p:
        return "backslash"
    if p.startswith("/"):
        return "absolute path"
    if re.match(r"^[A-Za-z]:", p):
        return "drive prefix"
    for ch in p:
        if ord(ch) < 0x20 or ord(ch) == 0x7F:
            return "control character"
    for seg in p.split("/"):
        if seg == "":
            return "empty segment"
        if seg in (".", ".."):
            return "'.' or '..' segment"
        bad = [c for c in seg if c in ':*?"<>|']
        if bad:
            return f"Windows-forbidden character {bad[0]!r}"
        if seg.endswith((" ", ".")):
            return "segment ends with a space or a dot"
        if seg.split(".")[0].upper() in WINDOWS_RESERVED:
            return "Windows reserved name"
    return None


def check_paths(paths):
    """Stop on the first unsafe path, a case-only collision, or a file that is
    also a directory. Runs before anything is written."""
    seen = {}
    dirs = set()
    for p in paths:
        why = path_problem(p)
        if why:
            raise Stop(f"unsafe path {p!r}: {why}")
        key = p.casefold()
        if key in seen:
            raise Stop(f"paths {seen[key]!r} and {p!r} differ only by case")
        seen[key] = p
        parts = p.split("/")
        for i in range(1, len(parts)):
            dirs.add("/".join(parts[:i]).casefold())
    for key, p in seen.items():
        if key in dirs:
            raise Stop(f"{p!r} is both a file and a directory")


# --- classification -----------------------------------------------------------


def classify(path, size):
    if any(path.startswith(pre) for pre in CACHE_PREFIXES):
        return "cache"
    if path.lower().endswith(CACHE_SUFFIXES):
        return "cache"
    if size > CACHE_ABOVE_BYTES:
        return "cache"
    return "embed"


def matches(pattern, path):
    """`*` is one path part's worth, except a trailing `/*` pattern that also
    takes anything below it."""
    if pattern.endswith("/*"):
        base = pattern[:-1]
        return path.startswith(base)
    rx = "^" + "[^/]*".join(re.escape(x) for x in pattern.split("*")) + "$"
    return re.match(rx, path) is not None


def check_required(rows):
    where = {r["path"]: r["where"] for r in rows}
    for pat in REQUIRED_EMBED:
        hit = [p for p in where if matches(pat, p)]
        if not hit:
            raise Stop(f"required embed {pat!r} matches no file in the copy")
        bad = [p for p in hit if where[p] != "embed"]
        if bad:
            raise Stop(f"required embed {pat!r} is cache for {bad[0]!r}")


# --- git ----------------------------------------------------------------------


def git(args, cwd=None, input=None):
    env = dict(os.environ, GIT_TERMINAL_PROMPT="0", LC_ALL="C")
    try:
        r = subprocess.run(
            ["git"] + args, cwd=cwd, input=input, capture_output=True, env=env
        )
    except FileNotFoundError:
        raise Stop("git is not installed")
    if r.returncode != 0:
        raise Stop(
            f"git {' '.join(args[:3])} failed: "
            + r.stderr.decode("utf-8", "replace").strip()
        )
    return r.stdout


def fetch(repo, commit, latest, work):
    """Clone upstream's history without blobs, check out the sparse set (that
    pulls the blobs in one batch) and return (repo dir, full commit sha)."""
    dest = os.path.join(work, "plugins")
    git(["clone", "--quiet", "--filter=blob:none", "--no-checkout", "--sparse", repo, dest])
    dirs = [
        "harness/pstack/claude-code",
        "pstack/automations",
        "pstack/assets",
        "pstack/.cursor-plugin",
        "cursor-team-kit/skills/deslop",
        "cursor-team-kit/skills/control-cli",
        "cursor-team-kit/skills/control-ui",
    ]
    git(["sparse-checkout", "set", "--cone"] + dirs, cwd=dest)
    if latest:
        commit = f"refs/remotes/origin/{DEFAULT_BRANCH}"
    try:
        full = git(["rev-parse", "--verify", f"{commit}^{{commit}}"], cwd=dest)
    except Stop:
        # Not reachable from the default branch's clone: ask for it by name.
        git(["fetch", "--quiet", "--filter=blob:none", "origin", commit], cwd=dest)
        full = git(["rev-parse", "--verify", "FETCH_HEAD^{commit}"], cwd=dest)
    full = full.decode().strip()
    git(["checkout", "--quiet", "--detach", full], cwd=dest)
    return dest, full


def read_tree(dest, commit):
    """Every wanted file at `commit` as dicts with upstream path, tree path,
    mode and bytes. Bytes come from the object store, not the work tree, so
    umask, autocrlf and attributes cannot touch them."""
    files = []
    for up, tree in SOURCES:
        out = git(["ls-tree", "-r", "-z", "--full-tree", commit, "--", up.rstrip("/")], cwd=dest)
        found = 0
        for rec in out.split(b"\0"):
            if not rec:
                continue
            meta, _, name = rec.partition(b"\t")
            mode, typ, sha = meta.decode().split(" ")
            try:
                name = name.decode("utf-8")
            except UnicodeDecodeError:
                raise Stop(f"upstream path is not UTF-8: {name!r}")
            if typ != "blob" or mode not in ("100644", "100755"):
                raise Stop(f"{name!r} is {typ} {mode} upstream; only plain files are carried")
            if up.endswith("/"):
                if not name.startswith(up):
                    raise Stop(f"unexpected tree entry {name!r} under {up!r}")
                rel = tree + name[len(up):]
            else:
                if name != up:
                    raise Stop(f"unexpected tree entry {name!r} for {up!r}")
                rel = tree
            files.append(
                {"path": rel, "upstream": name, "mode": mode[-3:], "sha": sha}
            )
            found += 1
        if found == 0:
            raise Stop(f"upstream {up!r} has no files at {commit[:12]}")
    check_paths([f["path"] for f in files])

    out = git(
        ["cat-file", "--batch"],
        cwd=dest,
        input="".join(f["sha"] + "\n" for f in files).encode(),
    )
    pos = 0
    for f in files:
        nl = out.index(b"\n", pos)
        head = out[pos:nl].split(b" ")
        if len(head) != 3 or head[1] != b"blob" or head[0].decode() != f["sha"]:
            raise Stop(f"cat-file answered {out[pos:nl]!r} for {f['upstream']!r}")
        size = int(head[2])
        f["data"] = out[nl + 1 : nl + 1 + size]
        if len(f["data"]) != size:
            raise Stop(f"short read for {f['upstream']!r}")
        pos = nl + 1 + size + 1
    return files


def commit_date(dest, commit):
    return git(["show", "-s", "--format=%cI", commit], cwd=dest).decode().strip()


# --- the copy -----------------------------------------------------------------


def build_rows(files):
    rows = []
    for f in files:
        data = f["data"]
        rows.append(
            {
                "path": f["path"],
                "upstream": f["upstream"],
                "bytes": len(data),
                "sha256": hashlib.sha256(data).hexdigest(),
                "mode": f["mode"],
                "where": classify(f["path"], len(data)),
                "data": data,
            }
        )
    rows.sort(key=lambda r: r["path"].encode("utf-8"))
    return rows


def manifest_bytes(rows):
    lines = [MANIFEST_HEAD]
    for r in rows:
        lines.append(
            "\t".join(
                [r["path"], r["upstream"], str(r["bytes"]), r["sha256"], r["mode"], r["where"]]
            )
        )
    return ("\n".join(lines) + "\n").encode("utf-8")


def pin_bytes(repo, commit, date):
    return f"repo {repo}\ncommit {commit}\ndate {date}\n".encode()


def parse_manifest(data):
    lines = data.decode("utf-8").split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    if not lines or lines[0] != MANIFEST_HEAD:
        raise Stop("MANIFEST.tsv has an unexpected header")
    rows = []
    for ln in lines[1:]:
        c = ln.split("\t")
        if len(c) != 6:
            raise Stop(f"MANIFEST.tsv row has {len(c)} columns: {ln!r}")
        rows.append(
            {
                "path": c[0],
                "upstream": c[1],
                "bytes": int(c[2]),
                "sha256": c[3],
                "mode": c[4],
                "where": c[5],
            }
        )
    return rows


def read_old():
    """(rows, pin text, router bytes) of the copy now on disk, or Nones."""
    mp = os.path.join(VENDOR, "MANIFEST.tsv")
    if not os.path.exists(mp):
        return None, None, None
    with open(mp, "rb") as fh:
        rows = parse_manifest(fh.read())
    pin = None
    pp = os.path.join(VENDOR, "PIN")
    if os.path.exists(pp):
        with open(pp, "rb") as fh:
            pin = fh.read().decode()
    router = None
    rp = os.path.join(VENDOR, *ROUTER.split("/"))
    if os.path.exists(rp):
        with open(rp, "rb") as fh:
            router = fh.read()
    return rows, pin, router


def pin_commit(pin_text):
    for ln in (pin_text or "").splitlines():
        if ln.startswith("commit "):
            return ln.split(" ", 1)[1].strip()
    return None


def disk_path(tree_path):
    return os.path.join(VENDOR, *tree_path.split("/"))


def write_copy(rows, pin):
    """Write the whole copy next to the old one and swap, so a failure in the
    middle leaves the old copy standing."""
    parent = os.path.dirname(VENDOR)
    os.makedirs(parent, exist_ok=True)
    new = tempfile.mkdtemp(prefix=".cursor-plugins.", dir=parent)
    try:
        for r in rows:
            if r["where"] != "embed":
                continue
            dst = os.path.join(new, *r["path"].split("/"))
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            with open(dst, "wb") as fh:
                fh.write(r["data"])
            os.chmod(dst, 0o755 if r["mode"] == "755" else 0o644)
        with open(os.path.join(new, "MANIFEST.tsv"), "wb") as fh:
            fh.write(manifest_bytes(rows))
        with open(os.path.join(new, "PIN"), "wb") as fh:
            fh.write(pin)
        if os.path.exists(VENDOR):
            shutil.rmtree(VENDOR)
        os.rename(new, VENDOR)
        os.chmod(VENDOR, 0o755)
    except BaseException:
        shutil.rmtree(new, ignore_errors=True)
        raise


def check_not_ignored(rows):
    """A path git ignores would be dropped from the commit without a word."""
    paths = [os.path.relpath(disk_path(r["path"]), ROOT).replace(os.sep, "/")
             for r in rows if r["where"] == "embed"]
    r = subprocess.run(
        ["git", "check-ignore", "-z", "--no-index", "--stdin"],
        cwd=ROOT, input="\0".join(paths).encode(), capture_output=True,
    )
    if r.returncode == 0 and r.stdout:
        hit = r.stdout.split(b"\0")[0].decode()
        raise Stop(f"git ignores {hit!r}; it would not reach the commit (check .gitignore)")


# --- comparing ----------------------------------------------------------------


def disk_differences(rows):
    """Paths where the copy on disk does not match `rows` (embed files only
    live on disk). Empty when it matches."""
    diffs = []
    want = {r["path"]: r for r in rows if r["where"] == "embed"}
    for p, r in want.items():
        fp = disk_path(p)
        if not os.path.isfile(fp):
            diffs.append(f"missing  {p}")
            continue
        with open(fp, "rb") as fh:
            data = fh.read()
        if len(data) != r["bytes"]:
            diffs.append(f"bytes    {p} ({len(data)} on disk, {r['bytes']} expected)")
        elif hashlib.sha256(data).hexdigest() != r["sha256"]:
            diffs.append(f"sha256   {p}")
        if os.name != "nt":
            exe = "755" if os.stat(fp).st_mode & 0o111 else "644"
            if exe != r["mode"]:
                diffs.append(f"mode     {p} ({exe} on disk, {r['mode']} expected)")
    for dirpath, _, names in os.walk(VENDOR):
        for n in names:
            rel = os.path.relpath(os.path.join(dirpath, n), VENDOR).replace(os.sep, "/")
            if rel in ("MANIFEST.tsv", "PIN"):
                continue
            if rel not in want:
                diffs.append(f"extra    {rel}")
    return sorted(diffs, key=lambda s: s.split(None, 1)[1])


# --- summary ------------------------------------------------------------------


def playbooks(router):
    """The lines of the router's `## Playbooks` section."""
    if router is None:
        return None
    out, on = [], False
    for ln in router.decode("utf-8", "replace").splitlines():
        if ln.startswith("## "):
            on = ln.strip() == "## Playbooks"
            continue
        if on and ln.strip():
            out.append(ln.rstrip())
    return out


def skill_dirs(rows):
    s = set()
    for r in rows:
        m = re.match(r"^pstack/skills/([^/]+)/", r["path"])
        if m:
            s.add(m.group(1))
    return s


def listing(title, items, limit=None):
    if not items:
        return
    print(f"  {title} ({len(items)})")
    shown = items if limit is None else items[:limit]
    for it in shown:
        print(f"    {it}")
    if limit is not None and len(items) > limit:
        print(f"    ... and {len(items) - limit} more")


def summarize(commit, rows, old_rows, old_router, new_router, written):
    emb = [r for r in rows if r["where"] == "embed"]
    cac = [r for r in rows if r["where"] == "cache"]
    print(f"commit  {commit}")
    print(f"embed   {len(emb)} files, {sum(r['bytes'] for r in emb):,} bytes")
    print(f"cache   {len(cac)} files, {sum(r['bytes'] for r in cac):,} bytes")
    if old_rows is None:
        print("against the previous MANIFEST.tsv: none (first copy)")
        return
    new = {r["path"]: r for r in rows}
    old = {r["path"]: r for r in old_rows}
    added = sorted(p for p in new if p not in old)
    removed = sorted(p for p in old if p not in new)
    changed = sorted(
        p for p in new
        if p in old and any(new[p][k] != old[p][k] for k in ("sha256", "bytes", "mode", "where"))
    )
    if not (added or removed or changed):
        print("against the previous MANIFEST.tsv: no change")
    else:
        print(
            f"against the previous MANIFEST.tsv: {len(added)} added, "
            f"{len(removed)} removed, {len(changed)} changed"
        )
        listing("added", [f"{p} [{new[p]['where']}]" for p in added])
        listing("removed", [f"{p} [{old[p]['where']}]" for p in removed])
        listing("changed", [f"{p} [{new[p]['where']}]" for p in changed])
    ob, nb = playbooks(old_router), playbooks(new_router)
    if ob is None:
        print("router playbooks: no previous router to compare")
    elif ob == nb:
        print("router playbooks: unchanged")
    else:
        print("router playbooks: changed")
        for ln in ob:
            if ln not in nb:
                print(f"    - {ln}")
        for ln in nb:
            if ln not in ob:
                print(f"    + {ln}")
    od, nd = skill_dirs(old_rows), skill_dirs(rows)
    if od == nd:
        print("skills directories: unchanged")
    else:
        print("skills directories: changed")
        for d in sorted(od - nd):
            print(f"    - {d}")
        for d in sorted(nd - od):
            print(f"    + {d}")


# --- commands -----------------------------------------------------------------


def build_from_upstream(args, old_pin):
    commit = args.commit
    if not args.latest and not commit:
        commit = pin_commit(old_pin)
        if not commit:
            raise Stop("no commit given and no PIN to read one from; pass <commit> or --latest")
    with tempfile.TemporaryDirectory(prefix="sync-pstack.") as work:
        dest, full = fetch(args.repo, commit, args.latest, work)
        date = commit_date(dest, full)
        rows = build_rows(read_tree(dest, full))
    emb = sum(r["bytes"] for r in rows if r["where"] == "embed")
    if emb > EMBED_LIMIT:
        raise Stop(
            f"embed bytes {emb:,} exceed {EMBED_LIMIT:,}; look at the embed/cache table again"
        )
    check_required(rows)
    return full, date, rows


def cmd_sync(args):
    old_rows, old_pin, old_router = read_old()
    full, date, rows = build_from_upstream(args, old_pin)
    new_router = next(r["data"] for r in rows if r["path"] == ROUTER)
    write_copy(rows, pin_bytes(args.repo, full, date))
    check_not_ignored(rows)
    summarize(full, rows, old_rows, old_router, new_router, True)
    return 0


def cmd_check(args):
    old_rows, old_pin, _ = read_old()
    if old_rows is None:
        raise Stop("nothing to check: vendor/cursor-plugins/MANIFEST.tsv does not exist")
    diffs = []
    if args.offline:
        rows = old_rows
        check_paths([r["path"] for r in rows])
        for r in rows:
            if r["where"] not in ("embed", "cache"):
                diffs.append(f"where    {r['path']} ({r['where']!r})")
        check_required(rows)
        for r in rows:
            if r["where"] == "cache" and os.path.exists(disk_path(r["path"])):
                diffs.append(f"cached   {r['path']} is a cache row but a file is committed")
    else:
        full, date, rows = build_from_upstream(args, old_pin)
        with open(os.path.join(VENDOR, "MANIFEST.tsv"), "rb") as fh:
            if fh.read() != manifest_bytes(rows):
                diffs.append("differs  MANIFEST.tsv")
        if old_pin != pin_bytes(args.repo, full, date).decode():
            diffs.append("differs  PIN")
        for r in rows:
            if r["where"] == "cache" and os.path.exists(disk_path(r["path"])):
                diffs.append(f"cached   {r['path']} is a cache row but a file is committed")
    diffs += disk_differences(rows)
    if diffs:
        print("the copy differs from " + ("its MANIFEST.tsv" if args.offline else "upstream") + ":")
        for d in diffs:
            print("  " + d)
        return 1
    emb = [r for r in rows if r["where"] == "embed"]
    print(f"ok: {len(emb)} embed files match "
          + ("MANIFEST.tsv" if args.offline else f"upstream {full}"))
    return 0


def cmd_self_test():
    bad = [
        "", "/etc/passwd", "a//b", "a/../b", "a/./b", "a\\b", "C:/x", "a/b:c", "a/b*",
        'a/"b', "a/<b", "a/b|c", "a/b?", "a/b.", "a/b ", "a/con", "a/NUL.txt", "a/b\tc",
        "a/b\nc", "a/", "../a", "a/COM1.md",
    ]
    for p in bad:
        if path_problem(p) is None:
            print(f"self-test FAILED: {p!r} was accepted")
            return 1
    for p in ["pstack/.gitignore", "pstack/skills/x/SKILL.md", "a/b.c/d", "pstack/.cursor-plugin/plugin.json"]:
        if path_problem(p):
            print(f"self-test FAILED: {p!r} was refused: {path_problem(p)}")
            return 1
    for paths in (["a/B", "a/b"], ["a", "a/b"]):
        try:
            check_paths(paths)
        except Stop:
            continue
        print(f"self-test FAILED: {paths!r} was accepted")
        return 1
    cases = [
        ("pstack/skills/statechart/scripts/x.ts", 10, "cache"),
        ("pstack/skills/statechart/SKILL.md", 10, "embed"),
        ("pstack/docs/guide/images/a.JPG", 10, "cache"),
        ("pstack/assets/logo.png", 10, "cache"),
        ("pstack/README.md", CACHE_ABOVE_BYTES, "embed"),
        ("pstack/README.md", CACHE_ABOVE_BYTES + 1, "cache"),
    ]
    for p, n, w in cases:
        if classify(p, n) != w:
            print(f"self-test FAILED: classify({p!r}, {n}) is not {w}")
            return 1
    if not matches("pstack/automations/*", "pstack/automations/benny/skills/a/SKILL.md"):
        print("self-test FAILED: deep glob")
        return 1
    if matches("pstack/agents/*.md", "pstack/agents/x/y.md"):
        print("self-test FAILED: one-part glob crossed a slash")
        return 1
    rows = [{"path": "a/b", "upstream": "u/b", "bytes": 3, "sha256": "0" * 64, "mode": "755", "where": "embed"}]
    if parse_manifest(manifest_bytes(rows)) != rows:
        print("self-test FAILED: manifest roundtrip")
        return 1
    print("self-test ok")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("commit", nargs="?", help="upstream commit to copy (default: the one in PIN)")
    ap.add_argument("--latest", action="store_true", help=f"copy the head of {DEFAULT_BRANCH}")
    ap.add_argument("--check", action="store_true", help="write nothing; compare and exit 1 on a difference")
    ap.add_argument("--offline", action="store_true", help="with --check: compare the disk to MANIFEST.tsv only")
    ap.add_argument("--repo", default=REPO, help="upstream repository URL or path (default: %(default)s)")
    ap.add_argument("--self-test", action="store_true", help="run the built-in checks (no network)")
    args = ap.parse_args()
    try:
        if args.self_test:
            return cmd_self_test()
        if args.latest and args.commit:
            raise Stop("give a commit or --latest, not both")
        if args.offline and not args.check:
            raise Stop("--offline goes with --check")
        return cmd_check(args) if args.check else cmd_sync(args)
    except Stop as e:
        print(f"sync-pstack: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
