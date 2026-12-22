"""The gate: the one way a branch reaches main. docs/GATE.md says how to use it and why each check is there.

usage: python tools/gate.py BRANCH -m "subject" [-F message-file] [--dry] [--full] [--wait MINUTES]
                            [--scratch PATH] [--no-private-words]

Steps, in order; the first failure stops it with main and origin as they were:
  1 lock     one landing at a time            5 tests    what changed decides what runs
  2 state    fetch; main is origin/main       6 picture  one headless picture of a new game
  3 merge    --no-ff in a scratch worktree    7 push     origin main, then the local main follows
  4 privacy  nothing private in what goes public
The last line is LANDED (or DRY OK) with the minutes of each step, or STOPPED with the step, the reason and the log.

Plain Python 3, no packages. Environment: ISOSTATE_GATE_SCRATCH (the scratch worktree), ISOSTATE_GATE_TARGET
(cargo's target folder, kept between runs), ISOSTATE_GLOBE_CACHE and ISOSTATE_SAVES (defaults under the gate's
folder in the common git directory). The builds, the tests and the picture get an APPDATA of the gate's own,
whatever the caller's is: on Windows the player's saved games are found under it.
"""
import argparse, ctypes, json, os, re, shutil, subprocess, sys, time, uuid, zlib

LIMIT = 3 * 3600          # seconds any one command may take
SOFT = 120                # seconds for a git command

# What must never reach the public repository. Words that are themselves private (names, employers) live in
# <common git dir>/info/private-words, never in git. Checked case-insensitively.
GENERIC = [
    ("a Windows home folder", r"\b[a-z]:[\\/]+(users|documents and settings)[\\/]+[^\\/\s'\"`]{2,}"),
    ("a home folder in Git Bash or WSL", r"/(mnt/)?[a-z]/users/[^/\s'\"`]{2,}"),
    ("a Mac home folder", r"/Users/[a-z0-9._-]{2,}"),
    ("a Linux home folder", r"/home/[a-z0-9._-]{2,}"),
    ("a user's AppData folder", r"appdata[\\/]+(local|roaming|locallow)\b"),
    ("an e-mail address", r"[a-z0-9._%+-]+@[a-z0-9-]+(\.[a-z0-9-]+)*\.[a-z]{2,}"),
    ("a private IP address", r"\b(10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b"),
    ("a key or token", r"gh[pousr]_[a-z0-9]{36}|github_pat_\w{20,}|sk-ant-[\w-]{20,}|sk-[a-z0-9]{32,}|AKIA[0-9A-Z]{16}"
                       r"|xox[abprs]-[\w-]{10,}|AIza[\w-]{35}|-----BEGIN [A-Z ]*PRIVATE KEY-----"),
]
# An address that is fine to publish: a noreply one, or one of the example domains.
PUBLIC_EMAIL = re.compile(r"noreply|@example\.(com|org|net)$", re.I)


class Stop(Exception):
    pass


# ---------------------------------------------------------------- running things

def run(args, cwd=None, limit=SOFT, log=None, env=None, check=True):
    """Runs a command; returns its output (stdout and stderr together). With check, a non-zero exit is a Stop."""
    try:
        p = subprocess.run(args, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                           stdin=subprocess.DEVNULL, timeout=limit)
    except subprocess.TimeoutExpired:
        raise Stop(f"{' '.join(args[:4])} ran past {limit // 60} minutes")
    out = p.stdout.decode("utf-8", "replace")
    if log:
        log.write(f"$ {' '.join(args)}   (in {cwd or '.'})\n{out}\n[exit {p.returncode}]\n")
        log.flush()
    if check and p.returncode != 0:
        tail = "\n".join(out.strip().splitlines()[-40:])
        raise Stop(f"{' '.join(args[:6])} failed (exit {p.returncode})\n{tail}")
    return out if check else (p.returncode, out)


def git(*a, cwd, log=None, check=True, limit=SOFT):
    return run(["git", "-c", "color.ui=never", *a], cwd=cwd, log=log, check=check, limit=limit)


def say(msg):
    print(msg, flush=True)


# ---------------------------------------------------------------- 1 lock

def alive(pid):
    if pid <= 0:
        return False
    if os.name == "nt":
        k = ctypes.windll.kernel32
        h = k.OpenProcess(0x1000, False, pid)        # PROCESS_QUERY_LIMITED_INFORMATION
        if not h:
            return ctypes.GetLastError() == 5         # access denied: it exists
        code = ctypes.c_ulong()
        k.GetExitCodeProcess(h, ctypes.byref(code))
        k.CloseHandle(h)
        return code.value == 259                      # STILL_ACTIVE
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    return True


def read_holder(lock):
    try:
        with open(os.path.join(lock, "holder"), encoding="utf-8") as f:
            return f.read()
    except OSError:
        return None


def take_lock(lock, branch, wait_min):
    """The lock is a folder holding the file holder (pid, token, branch, time). Made under another name and
    renamed into place, so it is never seen without its holder. A holder whose pid is gone on two looks five
    seconds apart is moved aside and the lock taken."""
    me = f"{os.getpid()} {uuid.uuid4().hex} {branch} {time.strftime('%Y-%m-%d %H:%M:%S')}\n"
    deadline = time.time() + wait_min * 60
    said = False
    while True:
        tmp = f"{lock}.new-{os.getpid()}"
        os.makedirs(tmp, exist_ok=True)
        with open(os.path.join(tmp, "holder"), "w", encoding="utf-8") as f:
            f.write(me)
        try:
            os.rename(tmp, lock)
            return me
        except OSError:
            shutil.rmtree(tmp, ignore_errors=True)
        held = read_holder(lock)
        if held is None:
            time.sleep(1)
            continue
        pid = int(held.split()[0]) if held.split() and held.split()[0].isdigit() else 0
        if not alive(pid):
            time.sleep(5)
            if read_holder(lock) == held and not alive(pid):
                aside = f"{lock}.dead-{os.getpid()}-{uuid.uuid4().hex[:6]}"
                try:
                    os.rename(lock, aside)
                except OSError:
                    continue
                if read_holder(aside) != held:          # someone took it between our look and the move
                    try:
                        os.rename(aside, lock)
                    except OSError:
                        pass
                    continue
                shutil.rmtree(aside, ignore_errors=True)
                say(f"took over a dead landing's lock (pid {pid} is gone): {held.split()[2]}")
                continue
            continue
        if time.time() >= deadline:
            raise Stop(f"another landing holds the lock: pid {pid}, branch {held.split()[2]}, since "
                       f"{' '.join(held.split()[3:5])}; give --wait MINUTES to queue")
        if not said:
            say(f"waiting for the landing of {held.split()[2]} (pid {pid})")
            said = True
        time.sleep(5)


def drop_lock(lock, me):
    if me and read_holder(lock) == me:
        shutil.rmtree(lock, ignore_errors=True)


# ---------------------------------------------------------------- 4 privacy

def privacy(sc, base, head, words, public_emails, owner, log):
    """Added lines, file names, commit messages, author and committer e-mails of base..head."""
    pats = [(why, re.compile(p, re.I)) for why, p in GENERIC] + [("a private word", re.compile(w, re.I)) for w in words]
    hits = []

    def scan(where, text):
        if owner:
            text = re.sub(re.escape(owner), "", text, flags=re.I)     # the repository's own public address
        for why, p in pats:
            for m in p.finditer(text):
                if why == "an e-mail address" and PUBLIC_EMAIL.search(m.group(0)):
                    continue
                hits.append(f"{where}: {why}: {text.strip()[:160]}")

    diff = git("diff", "--no-color", "--no-ext-diff", "--no-textconv", "-U0", base, head, cwd=sc, limit=600)
    name, lines, prev = "?", 0, ""
    for ln in diff.splitlines():
        if ln.startswith("+++ ") and prev.startswith("--- "):      # a file's header, not an added line
            name = ln[6:] if ln.startswith("+++ b/") else ln[4:]
        elif ln.startswith("+"):
            lines += 1
            scan(name, ln[1:])
        prev = ln
    files = git("diff", "--name-only", "--no-renames", base, head, cwd=sc).splitlines()
    for f in files:
        scan("file name", f)
    for ln in git("diff", "--raw", "--no-renames", base, head, cwd=sc).splitlines():
        if ln.split()[1:2] == ["160000"]:                              # a gitlink: a repository added by mistake
            hits.append(f"{ln.split(chr(9))[-1]}: an embedded git repository (a worktree added with git add -A?)")
    msgs = git("log", "--format=%H%x00%B%x00%ae%x00%ce%x01", f"{base}..{head}", cwd=sc)
    n = 0
    for rec in msgs.split("\x01"):
        parts = rec.strip("\n").split("\x00")
        if len(parts) < 4:
            continue
        n += 1
        h, body, ae, ce = parts[0][:9], parts[1], parts[2], parts[3]
        for ln in body.splitlines():
            scan(f"message of {h}", ln)
        for e in {ae, ce}:
            if e not in public_emails and not PUBLIC_EMAIL.search(e):
                hits.append(f"commit {h}: an author or committer e-mail not yet public on origin/main: {e}")
    for h in hits:
        log.write("privacy: " + h + "\n")
    if hits:
        raise Stop(f"{len(hits)} thing(s) that must not go public:\n  " + "\n  ".join(hits[:15]))
    return f"{lines} added lines, {len(files)} files, {n} commits"


# ---------------------------------------------------------------- 5 what runs

def plan_tests(sc, changed, full, env, log):
    """The commands to run, as (label, args) pairs, and whether a picture is wanted."""
    meta = json.loads(run(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=sc, env=env, log=None))
    root = os.path.normcase(os.path.abspath(sc))
    crates = {}                                      # name -> folder relative to the root, with /
    for p in meta["packages"]:
        d = os.path.relpath(os.path.dirname(p["manifest_path"]), root).replace("\\", "/")
        crates[p["name"]] = d
    users = {n: set() for n in crates}               # crate -> the crates of ours that depend on it
    for p in meta["packages"]:
        for d in p["dependencies"]:
            if d["name"] in users:
                users[d["name"]].add(p["name"])
    touched, data, other, gate_changed = set(), [], [], False
    for f in changed:
        if f in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
            touched |= set(crates)
        elif f.startswith("data/"):
            data.append(f)
        elif f.startswith("docs/") or f.endswith(".md"):
            continue
        elif f.startswith("tools/gate"):
            gate_changed = True
        else:
            owner = [n for n, d in crates.items() if f.startswith(d + "/")]
            if owner:
                touched.add(owner[0])
            else:
                other.append(f)
    for f in data:                                   # a crate whose sources name the data file reads it
        top = "data/" + f.split("/")[1]
        for n, d in crates.items():
            for dp, _, fs in os.walk(os.path.join(sc, d, "src")):
                if any(top in open(os.path.join(dp, x), encoding="utf-8", errors="replace").read()
                       for x in fs if x.endswith(".rs")):
                    touched.add(n)
                    break
    if full:
        touched = set(crates)
    todo, seen = list(touched), set()
    while todo:
        n = todo.pop()
        if n not in seen:
            seen.add(n)
            todo += users[n]
    core_toml = os.path.join(sc, "crates", "isostate-core", "Cargo.toml")
    whole = os.path.exists(os.path.join(sc, "crates", "isostate-core", "tests", "whole_game.rs"))
    want_whole = full or data or any(c in touched for c in ("isostate-core", "isostate-globe")) \
        or any(f in ("Cargo.toml", "Cargo.lock") for f in changed)
    cmds = []
    if "isostate-core" in seen:
        runner = os.path.join(sc, "crates", "isostate-core", "run_tests.py")
        if os.path.exists(runner):                   # the quick set, unless --full (docs/START.md, the first rule)
            cmds.append(("the core's tests", [sys.executable, runner, "--profile", "work", *([] if full else ["--quick"])]))
        else:
            cmds.append(("the core's tests", ["cargo", "test", "--profile", "work", "-p", "isostate-core"]))
        seen.discard("isostate-core")
    elif want_whole and whole:
        named = re.search(r'name\s*=\s*"whole_game"', open(core_toml, encoding="utf-8").read())
        args = ["--test", "whole_game"] if named else ["--test", "all", "whole_game::"]
        cmds.append(("the whole game", ["cargo", "test", "--profile", "work", "-p", "isostate-core", *args]))
    if want_whole and os.path.exists(os.path.join(sc, "crates", "isostate-core", "src", "report.rs")):
        # ten years from each of the three starts: it fails only where a play stops or its money does not balance
        cmds.append(("ten years from each start", ["cargo", "run", "--profile", "work", "-p", "isostate-core", "--",
                     "report", "--seeds", "7", "--start", "all", "--end-year", "1760"]))
    if want_whole and not whole:
        say("  note: tests/whole_game.rs is not in the tree yet; the core's own tests stand for it")
    if seen:
        ps = [x for n in sorted(seen) for x in ("-p", n)]
        cmds.append(("tests of " + ", ".join(sorted(seen)), ["cargo", "test", "--profile", "work", "--no-fail-fast", *ps]))
    if gate_changed:
        cmds.append(("the gate's own trials", [sys.executable, os.path.join(sc, "tools", "gate_test.py")]))
    picture = "isostate-viewer" in crates and (full or "isostate-viewer" in (seen | touched) or bool(data))
    if other:
        say(f"  not tested by anything here: {', '.join(other[:8])}{' ...' if len(other) > 8 else ''}")
    return cmds, picture


# ---------------------------------------------------------------- 6 picture

def png_colours(path):
    """More than one colour? Reads an 8-bit PNG (grey, RGB, grey with alpha or RGBA) with no packages."""
    with open(path, "rb") as f:
        b = f.read()
    if b[:8] != b"\x89PNG\r\n\x1a\n":
        raise Stop(f"{path} is not a PNG")
    i, idat, w, h, ct = 8, b"", 0, 0, 0
    while i < len(b):
        n = int.from_bytes(b[i:i + 4], "big")
        kind, body = b[i + 4:i + 8], b[i + 8:i + 8 + n]
        if kind == b"IHDR":
            w, h, depth, ct, il = int.from_bytes(body[:4], "big"), int.from_bytes(body[4:8], "big"), body[8], body[9], body[12]
            if depth != 8 or ct not in (0, 2, 4, 6) or il:
                return True                          # a kind it cannot read: its existence is enough
        elif kind == b"IDAT":
            idat += body
        i += 12 + n
    bpp = {0: 1, 2: 3, 4: 2, 6: 4}[ct]
    raw, stride, prev, first = zlib.decompress(idat), w * bpp, bytearray(w * bpp), None
    for y in range(h):
        ft, row = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for x in range(stride):
            a = row[x - bpp] if x >= bpp else 0
            c = prev[x - bpp] if x >= bpp else 0
            up = prev[x]
            if ft == 1: row[x] = (row[x] + a) & 255
            elif ft == 2: row[x] = (row[x] + up) & 255
            elif ft == 3: row[x] = (row[x] + (a + up) // 2) & 255
            elif ft == 4:
                p = a + up - c
                pa, pb, pc = abs(p - a), abs(p - up), abs(p - c)
                row[x] = (row[x] + (a if pa <= pb and pa <= pc else up if pb <= pc else c)) & 255
        first = first or bytes(row[:bpp])
        if row != first * w:
            return True
        prev = row
    return False


# ---------------------------------------------------------------- the landing

def main():
    ap = argparse.ArgumentParser(description="Land a local branch on main (docs/GATE.md).")
    ap.add_argument("branch")
    ap.add_argument("-m", dest="subject", required=True, help="the merge commit's subject")
    ap.add_argument("-F", dest="file", help="a file holding the rest of the message")
    ap.add_argument("--dry", action="store_true", help="everything but the push")
    ap.add_argument("--full", action="store_true", help="every crate's tests and the picture")
    ap.add_argument("--wait", type=float, default=0, metavar="MINUTES", help="queue behind another landing")
    ap.add_argument("--scratch", default=os.environ.get("ISOSTATE_GATE_SCRATCH"))
    ap.add_argument("--no-private-words", action="store_true")
    a = ap.parse_args()

    os.environ.update(GIT_TERMINAL_PROMPT="0", GCM_INTERACTIVE="never", GIT_ASKPASS="")
    here = os.getcwd()                                # run from any checkout of the repository
    common = os.path.abspath(os.path.join(here, git("rev-parse", "--git-common-dir", cwd=here).strip()))
    top = os.path.dirname(common)                     # the main checkout holds the common .git
    gdir = os.path.join(common, "gate")
    os.makedirs(os.path.join(gdir, "logs"), exist_ok=True)
    logpath = os.path.join(gdir, "logs", time.strftime("%Y%m%d-%H%M%S-") + re.sub(r"[^\w.-]", "_", a.branch) + ".log")
    log = open(logpath, "w", encoding="utf-8")
    lock, me, step, times, t0 = os.path.join(gdir, "lock"), None, "lock", [], time.time()

    def done(name):
        nonlocal t0
        times.append(f"{name} {(time.time() - t0) / 60:.1f}")
        t0 = time.time()

    try:
        say(f"gate: {a.branch}{' (dry)' if a.dry else ''}; log {logpath}")
        me = take_lock(lock, a.branch, a.wait)
        done("lock")

        step = "state"
        git("fetch", "--prune", "origin", cwd=top, log=log, limit=600)
        main_c = git("rev-parse", "refs/heads/main", cwd=top).strip()
        base = git("rev-parse", "refs/remotes/origin/main", cwd=top).strip()
        if main_c != base:
            raise Stop(f"local main ({main_c[:9]}) is not origin/main ({base[:9]}): bring it level first")
        if a.branch.startswith("contrib/"):
            raise Stop("a contrib/* branch is never landed itself: land a night/<x>-land branch cut from it")
        rc, tip = git("rev-parse", "--verify", "--quiet", f"refs/heads/{a.branch}^{{commit}}", cwd=top, check=False)
        if rc != 0:
            raise Stop(f"no local branch named {a.branch}")
        tip = tip.strip()
        if not git("rev-list", f"{base}..{tip}", cwd=top).strip():
            raise Stop(f"{a.branch} has nothing that main lacks")
        words = []
        pw = os.path.join(common, "info", "private-words")
        if os.path.exists(pw):
            words = [w.strip() for w in open(pw, encoding="utf-8") if w.strip() and not w.startswith("#")]
        elif not a.no_private_words:
            raise Stop(f"{pw} is missing: write the private words there, one regular expression a line "
                       "(docs/GATE.md), or give --no-private-words")
        done("state")

        step = "merge"
        sc = os.path.abspath(a.scratch or os.path.join(top, ".claude", "worktrees", "_gate"))
        if not os.path.exists(os.path.join(sc, ".git")):
            git("worktree", "prune", cwd=top, log=log)
            git("worktree", "add", "--detach", sc, base, cwd=top, log=log, limit=600)
        rel = os.path.relpath(sc, top).replace("\\", "/")
        ex = os.path.join(common, "info", "exclude")                # a scratch inside the checkout is never added
        if not rel.startswith("..") and "/" + rel + "/" not in (open(ex).read() if os.path.exists(ex) else ""):
            os.makedirs(os.path.dirname(ex), exist_ok=True)
            open(ex, "a").write(f"\n/{rel}/\n")
        if os.path.normcase(os.path.abspath(os.path.join(sc, git("rev-parse", "--git-common-dir", cwd=sc).strip()))) \
                != os.path.normcase(common):
            raise Stop(f"{sc} is not a worktree of this repository")
        git("merge", "--abort", cwd=sc, check=False)
        git("checkout", "--detach", "--force", base, cwd=sc, log=log, limit=600)
        git("reset", "--hard", base, cwd=sc, log=log, limit=600)
        git("clean", "-fd", cwd=sc, log=log, limit=600)              # ignored files (target/) are kept
        msg = a.subject.strip() + "\n"
        if a.file:
            msg += "\n" + open(a.file, encoding="utf-8").read().strip() + "\n"
        mf = os.path.join(gdir, "message.txt")
        open(mf, "w", encoding="utf-8").write(msg)
        rc, out = git("merge", "--no-ff", "--no-edit", "-F", mf, tip, cwd=sc, log=log, check=False, limit=600)
        if rc != 0:
            git("merge", "--abort", cwd=sc, check=False)
            raise Stop("the branch does not merge cleanly onto main: merge main into it and settle the conflicts\n"
                       + "\n".join(out.strip().splitlines()[-10:]))
        made = git("rev-parse", "HEAD", cwd=sc).strip()
        done("merge")

        step = "privacy"
        public = set(git("log", "--format=%ae%n%ce", base, cwd=top, limit=600).split())
        url = git("remote", "get-url", "origin", cwd=top, check=False)[1]
        owner = (re.search(r"github\.com[:/]([^/]+)/", url) or [None, None])[1]
        say("  privacy: " + privacy(sc, base, made, words, public, owner, log))
        done("privacy")

        step = "tests"
        env = dict(os.environ)
        env["CARGO_TARGET_DIR"] = os.path.abspath(os.environ.get("ISOSTATE_GATE_TARGET") or os.path.join(sc, "target"))
        env.setdefault("ISOSTATE_GLOBE_CACHE", os.path.join(gdir, "planets"))
        env.setdefault("ISOSTATE_SAVES", os.path.join(gdir, "saves"))
        # the player's own folder is found under APPDATA on Windows, so nothing run here is told the real one.
        # (Set and not setdefault: Windows always gives one. cargo and rustup find their folders by CARGO_HOME,
        # RUSTUP_HOME and the home folder, never by APPDATA.)
        env["APPDATA"] = os.path.join(gdir, "appdata")
        os.makedirs(env["APPDATA"], exist_ok=True)
        changed = git("diff", "--name-only", base, made, cwd=sc).splitlines()
        cmds, picture = [], False
        if all(f.startswith("docs/") or f.endswith(".md") for f in changed) and not a.full:
            say("  only pages changed: nothing to build")
        else:
            cmds, picture = plan_tests(sc, changed, a.full, env, log)
        for label, cmd in cmds:
            say(f"  {label}: {' '.join(os.path.basename(c) if i == 0 else c for i, c in enumerate(cmd))}")
            run(cmd, cwd=sc, env=env, limit=LIMIT, log=log)
        done("tests")

        step = "picture"
        if picture:
            run(["cargo", "build", "--profile", "work", "-p", "isostate-viewer"], cwd=sc, env=env, limit=LIMIT, log=log)
            exe = os.path.join(env["CARGO_TARGET_DIR"], "work", "isostate-viewer" + (".exe" if os.name == "nt" else ""))
            shot = os.path.join(gdir, "new-game.png")
            if os.path.exists(shot):
                os.remove(shot)
            run([exe, "--new", "--shot", shot], cwd=sc, env=env, limit=1800, log=log)
            if not os.path.exists(shot):
                raise Stop("the viewer wrote no picture")
            if not png_colours(shot):
                raise Stop(f"the picture of a new game is one colour: {shot}")
            say(f"  picture: {shot}")
        done("picture")

        if git("status", "--porcelain", "--untracked-files=no", cwd=sc).strip() or \
                git("rev-parse", "HEAD", cwd=sc).strip() != made:
            raise Stop("the scratch moved or a tracked file changed during the tests (a Cargo.lock rewritten?)")
        if a.dry:
            say(f"DRY OK {made[:9]}  " + ", ".join(times))
            return 0

        step = "push"
        git("fetch", "origin", cwd=top, log=log, limit=600)
        if git("rev-parse", "refs/remotes/origin/main", cwd=top).strip() != base:
            raise Stop("origin/main moved while the gate ran: run it again")
        git("push", "origin", f"{made}:refs/heads/main", cwd=top, log=log, limit=600)
        git("fetch", "origin", cwd=top, log=log, limit=600, check=False)
        follow = "main moved forward"
        wts = git("worktree", "list", "--porcelain", cwd=top)
        on_main = [blk.split("\n")[0][9:] for blk in wts.split("\n\n") if "branch refs/heads/main" in blk]
        if on_main:
            rc, out = git("merge", "--ff-only", made, cwd=on_main[0], log=log, check=False)
            if rc != 0:
                way = re.findall(r"^\t(.+)$", out, re.M)
                follow = (f"LANDED on origin, but the checkout at {on_main[0]} did not follow"
                          + (f" (in the way: {', '.join(way[:5])}; move them aside)" if way else "")
                          + ": then run git merge --ff-only origin/main there")
                say("  " + follow)
        else:
            git("update-ref", "refs/heads/main", made, base, cwd=top, log=log)
        done("push")
        say(f"LANDED {made[:9]}  " + ", ".join(times))
        return 0
    except Stop as e:
        log.write(f"STOPPED at {step}: {e}\n")
        say(f"STOPPED {step}: {e}\nlog: {logpath}")
        return 1
    except KeyboardInterrupt:
        say(f"STOPPED {step}: interrupted\nlog: {logpath}")
        return 1
    finally:
        drop_lock(lock, me)
        log.close()


if __name__ == "__main__":
    sys.exit(main())
