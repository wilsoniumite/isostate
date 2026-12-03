"""What the contributors' branches hold that main does not (CONTRIBUTING.md).

usage: python tools/contrib.py [--quiet] [--no-fetch] [--base REF]

Fetches every `contrib/*` branch from origin, then lists for each the commits not yet on the base
(origin/main unless --base names another ref), newest first, and the files they touch. It also says
whether the branch has taken in the base's latest commit, so a branch that is behind main is visible.
--quiet prints nothing when no branch has anything new, which is how the SessionStart hook in
CONTRIBUTING.md runs it. --no-fetch reads the refs as they are. It only reads: nothing is merged.
"""
import subprocess, sys


def git(*args, check=True):
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    if check and r.returncode != 0:
        raise SystemExit(f"git {' '.join(args)}: {r.stderr.strip()}")
    return r.stdout.strip()


def main(argv):
    quiet = "--quiet" in argv
    fetch = "--no-fetch" not in argv
    base = "origin/main"
    if "--base" in argv:
        i = argv.index("--base")
        if i + 1 >= len(argv):
            raise SystemExit("--base needs a ref after it")
        base = argv[i + 1]

    if fetch:
        r = subprocess.run(["git", "fetch", "--quiet", "--prune", "origin", "main",
                            "+refs/heads/contrib/*:refs/remotes/origin/contrib/*"],
                           capture_output=True, text=True)
        if r.returncode != 0 and not quiet:
            print(f"(fetch failed, reading the refs as they are: {r.stderr.strip()})")

    branches = [b for b in git("for-each-ref", "--format=%(refname:short)", "refs/remotes/origin/contrib/").splitlines() if b]
    lines = []
    for b in branches:
        new = git("log", "--format=%h %ad %s", "--date=format:%d %b %H:%M", f"{base}..{b}").splitlines()
        if not new:
            continue
        files = git("diff", "--stat=100", "--stat-count=15", f"{base}...{b}").splitlines()
        behind = git("rev-list", "--count", f"{b}..{base}")
        lines.append(f"{b}: {len(new)} commit(s) not on {base}" + ("" if behind == "0" else f"; it has not taken in the last {behind} commit(s) of {base}"))
        lines += [f"  {c}" for c in new[:20]]
        if len(new) > 20:
            lines.append(f"  ... and {len(new) - 20} more")
        lines += [f"    {f.strip()}" for f in files]
    if lines:
        print("Contributors' branches with work not yet on main (CONTRIBUTING.md, \"For the managing session\"):")
        print("\n".join(lines))
    elif not quiet:
        print(f"No contrib/* branch has anything that {base} lacks ({len(branches)} branch(es) looked at).")


if __name__ == "__main__":
    main(sys.argv[1:])
