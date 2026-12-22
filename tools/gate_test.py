"""Trials of tools/gate.py on a tiny repository of its own, never on the real remote.

usage: python tools/gate_test.py [--keep]

It makes, in a new folder (under GATE_TRIAL_DIR if set, else the system's temporary folder), a bare
repository as `origin` and a clone of it with a two-crate workspace (a core with one test, a viewer that
writes a picture), then lands branches through the gate and checks what it did:
a page of docs lands; a private word in a message, an address in an added line and a new author's
e-mail stop at privacy; a broken core test stops at tests with main unmoved; a contrib/* branch and a
missing private-words file stop at state; two landings at once (the second waits, a third without
--wait stops); what is run writes in the gate's own APPDATA and not in the caller's; a dead landing's lock
is taken over; --dry pushes nothing. About two minutes.
"""
import os, shutil, struct, subprocess, sys, tempfile, time, zlib

GATE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "gate.py")
WORD = "zorblax"                                   # the trial's private word, made up
ME = ("-c", "user.name=Gate Trial", "-c", "user.email=gate-trial@users.noreply.github.com")


def sh(*a, cwd, env=None, ok=True):
    p = subprocess.run(a, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    out = p.stdout.decode("utf-8", "replace")
    if ok and p.returncode:
        sys.exit(f"failed: {' '.join(a)}\n{out}")
    return out


def png(path, colours):
    """A 2x2 RGB picture of the given colours (four (r, g, b) triples)."""
    raw = b"".join(b"\0" + bytes(sum(colours[y * 2:y * 2 + 2], ())) for y in range(2))
    def chunk(k, d):
        return struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d) & 0xffffffff)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 2, 2, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))


def write(root, files):
    for name, text in files.items():
        p = os.path.join(root, name)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)


CORE_LIB = """pub fn add(a: i64, b: i64) -> i64 { a + b }
#[cfg(test)]
mod tests {
    #[test]
    fn adds() { assert_eq!(super::add(2, 2), 4); }
}
"""
VIEWER = """fn main() {
    let a: Vec<String> = std::env::args().collect();
    let shot = a.iter().position(|x| x == "--shot").map(|i| a[i + 1].clone()).expect("--shot");
    assert_eq!(isostate_core::add(1, 1), 2);
    std::fs::write(shot, include_bytes!("../shot.png")).unwrap();
    std::fs::write(std::path::Path::new(&std::env::var("APPDATA").unwrap()).join("written"), "x").unwrap();
}
"""


def setup(root):
    bare, work = os.path.join(root, "origin.git"), os.path.join(root, "work")
    sh("git", "init", "-q", "--bare", "-b", "main", bare, cwd=root)
    sh("git", "init", "-q", "-b", "main", work, cwd=root)
    write(work, {
        ".gitignore": "target/\n.claude/\n",
        "Cargo.toml": '[workspace]\nresolver = "2"\nmembers = ["crates/*"]\n\n[profile.work]\ninherits = "release"\n'
                      'incremental = true\n',
        "crates/isostate-core/Cargo.toml": '[package]\nname = "isostate-core"\nversion = "0.1.0"\nedition = "2021"\n',
        "crates/isostate-core/src/lib.rs": CORE_LIB,
        "crates/isostate-viewer/Cargo.toml": '[package]\nname = "isostate-viewer"\nversion = "0.1.0"\nedition = "2021"\n\n'
                                             '[dependencies]\nisostate-core = { path = "../isostate-core" }\n',
        "crates/isostate-viewer/src/main.rs": VIEWER,
        "docs/README.md": "# Trial\n",
    })
    png(os.path.join(work, "crates", "isostate-viewer", "shot.png"), [(0, 0, 0), (255, 0, 0), (0, 255, 0), (0, 0, 255)])
    os.makedirs(os.path.join(work, "tools"))
    shutil.copy(GATE, os.path.join(work, "tools", "gate.py"))
    sh("cargo", "generate-lockfile", cwd=work)
    sh("git", "add", "-A", cwd=work)
    sh("git", *ME, "commit", "-q", "-m", "A trial workspace", cwd=work)
    sh("git", "remote", "add", "origin", bare, cwd=work)
    sh("git", "push", "-q", "origin", "main", cwd=work)
    sh("git", "branch", "-q", "--set-upstream-to=origin/main", cwd=work)
    os.makedirs(os.path.join(work, ".git", "info"), exist_ok=True)
    write(work, {".git/info/private-words": "# the trial's private words\n" + WORD + "\n"})
    return bare, work


def branch(work, name, files, message="Add a page", who=ME):
    sh("git", "checkout", "-q", "-b", name, "main", cwd=work)
    write(work, files)
    sh("git", "add", "-A", cwd=work)
    sh("git", *who, "commit", "-q", "-m", message, cwd=work)
    sh("git", "checkout", "-q", "main", cwd=work)


def main():
    keep = "--keep" in sys.argv
    base = os.environ.get("GATE_TRIAL_DIR") or tempfile.gettempdir()
    os.makedirs(base, exist_ok=True)
    root = tempfile.mkdtemp(prefix="gate-trial-", dir=base)
    bare, work = setup(root)
    player = os.path.join(root, "player")              # the caller's APPDATA, which nothing may write in
    os.makedirs(player)
    env = dict(os.environ, APPDATA=player, ISOSTATE_GATE_TARGET=os.path.join(root, "target"),
               ISOSTATE_GATE_SCRATCH=os.path.join(root, "scratch"),
               ISOSTATE_GLOBE_CACHE=os.path.join(root, "planets"), ISOSTATE_SAVES=os.path.join(root, "saves"),
               GIT_AUTHOR_NAME="Gate Trial", GIT_AUTHOR_EMAIL="gate-trial@users.noreply.github.com",
               GIT_COMMITTER_NAME="Gate Trial", GIT_COMMITTER_EMAIL="gate-trial@users.noreply.github.com")
    gate_py = os.path.join(work, "tools", "gate.py")
    failures = []

    def origin_main():
        return sh("git", "rev-parse", "main", cwd=bare).strip()

    def land(name, *extra, wait=True):
        args = [sys.executable, gate_py, name, "-m", f"Land {name}", *extra]
        if not wait:
            return subprocess.Popen(args, cwd=work, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        p = subprocess.run(args, cwd=work, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return p.stdout.decode("utf-8", "replace")

    def expect(trial, out, word, moved, before):
        last = [l for l in out.splitlines() if l.startswith(("LANDED", "STOPPED", "DRY OK"))]
        good = bool(last) and last[-1].startswith(word) and (origin_main() != before) == moved
        print(f"{'ok  ' if good else 'FAIL'} {trial}: {last[-1][:110] if last else '(no last line)'}", flush=True)
        if not good:
            failures.append(trial)
            print(out)

    # gate.py's picture check, on its own
    sys.path.insert(0, os.path.dirname(GATE))
    import gate
    one = os.path.join(root, "one.png")
    png(one, [(9, 9, 9)] * 4)
    if gate.png_colours(one) or not gate.png_colours(os.path.join(work, "crates", "isostate-viewer", "shot.png")):
        failures.append("png_colours")
    print(f"{'ok  ' if 'png_colours' not in failures else 'FAIL'} the picture check tells one colour from four")

    branch(work, "docs-1", {"docs/one.md": "A page.\n"})
    m = origin_main(); expect("a page of docs lands", land("docs-1"), "LANDED", True, m)
    if sh("git", "rev-parse", "main", cwd=work) != sh("git", "rev-parse", "main", cwd=bare):
        failures.append("main follows"); print("FAIL the local main did not follow")

    branch(work, "dry-1", {"docs/dry.md": "Dry.\n"})
    m = origin_main(); expect("--dry pushes nothing", land("dry-1", "--dry"), "DRY OK", False, m)

    branch(work, "secret-msg", {"docs/two.md": "Two.\n"}, message=f"Add a page {WORD.upper()} wrote")
    m = origin_main(); expect("a private word in a message stops", land("secret-msg"), "STOPPED privacy", False, m)

    branch(work, "secret-line", {"docs/three.md": "Write to " + "someone" + "@" + "corp.invalid" + " for more.\n"})
    m = origin_main(); expect("an e-mail address in an added line stops", land("secret-line"), "STOPPED privacy", False, m)

    branch(work, "new-author", {"docs/four.md": "Four.\n"},
           who=("-c", "user.name=Somebody", "-c", "user.email=somebody" + "@" + "corp.invalid"))
    m = origin_main(); expect("a new author's e-mail stops", land("new-author"), "STOPPED privacy", False, m)

    branch(work, "broken", {"crates/isostate-core/src/lib.rs": CORE_LIB.replace("a + b", "a - b")}, "Break the sum")
    m = origin_main(); expect("a broken core test stops, main unmoved", land("broken"), "STOPPED tests", False, m)

    branch(work, "contrib/someone", {"docs/five.md": "Five.\n"})
    m = origin_main(); expect("a contrib/* branch stops", land("contrib/someone"), "STOPPED state", False, m)

    pw = os.path.join(work, ".git", "info", "private-words")
    os.rename(pw, pw + ".away")
    branch(work, "no-words", {"docs/six.md": "Six.\n"})
    m = origin_main(); expect("a missing private-words file stops", land("no-words"), "STOPPED state", False, m)
    os.rename(pw + ".away", pw)

    # two at once: a core change whose test takes 20 s holds the lock; a third without --wait stops
    slow_lib = CORE_LIB.replace("fn adds() {", "fn adds() { std::thread::sleep(std::time::Duration::from_secs(20));")
    branch(work, "slow", {"crates/isostate-core/src/lib.rs": slow_lib}, "Make the test slow")
    branch(work, "docs-2", {"docs/seven.md": "Seven.\n"})
    branch(work, "docs-3", {"docs/eight.md": "Eight.\n"})
    m = origin_main()
    first = land("slow", wait=False)
    lock = os.path.join(work, ".git", "gate", "lock")
    for _ in range(120):
        if os.path.exists(lock):
            break
        time.sleep(0.5)
    expect("a second landing without --wait stops", land("docs-3"), "STOPPED lock", False, m)
    second = land("docs-2", "--wait", "5")
    out1 = first.communicate()[0].decode("utf-8", "replace")
    expect("the first of two at once lands (with its picture)", out1, "LANDED", True, m)
    if "picture:" not in out1:
        failures.append("picture"); print("FAIL no picture was taken for a core change")
    own = os.path.join(work, ".git", "gate", "appdata", "written")
    if os.listdir(player) or not os.path.exists(own):
        failures.append("appdata"); print("FAIL the picture's program was given the caller's APPDATA")
    else:
        print("ok   what the gate runs writes in the gate's own APPDATA")
    expect("the second of two at once waits, then lands", second, "LANDED", True, m)
    if "waiting for the landing of slow" not in second:
        failures.append("waited"); print("FAIL the second did not say it waited")

    # a dead landing's lock
    dead = subprocess.Popen([sys.executable, "-c", "pass"]); dead.wait()
    os.makedirs(lock)
    write(lock, {"holder": f"{dead.pid} deadbeef old-branch 2026-01-01 00:00:00\n"})
    branch(work, "docs-4", {"docs/nine.md": "Nine.\n"})
    m = origin_main(); out = land("docs-4")
    expect("a dead lock is taken over", out, "LANDED", True, m)
    if "took over a dead landing's lock" not in out:
        failures.append("dead lock"); print("FAIL it did not say it took over")

    if not keep:
        sh("git", "worktree", "remove", "--force", env["ISOSTATE_GATE_SCRATCH"], cwd=work, ok=False)
        shutil.rmtree(root, ignore_errors=True)
    else:
        print(f"kept: {root}")
    print("all trials passed" if not failures else f"{len(failures)} trial(s) failed: {', '.join(failures)}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
