# The gate

Everything reaches `main` through `tools/gate.py`. It merges a local branch, checks it, and pushes it. Nothing else pushes to `main`.

## How to land

From the main checkout, on `main`:

```
python tools/gate.py BRANCH -m "What the branch does" [-F more-of-the-message.txt]
```

`--dry` does everything but the push. `--full` runs every crate's tests, the core's whole set and the picture: for cutting a version, once the recorded games are taken again on its branch. `--wait MINUTES` queues behind another landing. `--scratch PATH` (or `ISOSTATE_GATE_SCRATCH`) moves the scratch worktree; `ISOSTATE_GATE_TARGET` moves cargo's builds, kept between runs. The last line is `LANDED hash` with the minutes of each step, or `STOPPED step: reason` and the log's path. Logs, the lock, the planets and the picture live in `.git/gate/`.

## What it checks, and why

1. **Lock.** One landing at a time, so that two never race for `main`. The lock is the folder `.git/gate/lock`, holding the pid and the branch. A lock whose pid has gone on two looks five seconds apart is taken over.
2. **State.** It fetches. Local `main` must equal `origin/main`, so a landing always starts from what is public. The branch must exist and add something. A `contrib/*` branch is never landed itself: a `night/<x>-land` branch cut from it carries the mends.
3. **Merge.** `--no-ff` in a scratch worktree (`.claude/worktrees/_gate` by default, made when missing), so the main checkout is never touched until the push.
4. **Privacy.** The repository is public. It reads every added line, every file name, every commit message, and every author and committer e-mail of the commits that would go public. It stops on home folders, user paths, e-mail addresses that are not noreply ones, private IP addresses, keys and tokens, the private words, an embedded repository, and an author e-mail that origin/main has not already published.
5. **Tests.** What changed decides what runs. Pages only (`docs/`, any `.md`): no build. A crate's files: the tests of that crate and of every crate that depends on it (read from `cargo metadata`). The core runs the quick set of its `run_tests.py`, then ten years from each of the three starts, which stops only on a crash or on money that does not balance. The slow tests, the recorded games among them, wait for `--full` ([START.md](START.md), the first rule). `Cargo.toml`, `Cargo.lock` or `rust-toolchain.toml`: every crate. A file of `data/`: the crates whose sources name it, and the core's whole-game test. Changes to `tools/gate*.py`: `tools/gate_test.py`. Other files are named and not tested.
6. **Picture.** When the viewer, a crate it uses, or `data/` changed: one headless picture of a new game. It must exist and hold more than one colour. This is the cheapest proof that the game starts. Its path is printed.
7. **Push.** It fetches once more and stops if `origin/main` moved. It pushes the merge commit to `origin main`. Then the checkout on `main` follows with `git merge --ff-only`.

## Private words

Words that are private themselves, such as names, live in `.git/info/private-words`, one regular expression a line, case ignored, `#` for a comment. That file is never in git. To add a word, add a line. The gate stops if the file is missing, unless `--no-private-words` is given. Do that only in a fresh clone that has no private words to guard.

## When it stops

- **lock**: another landing is running. Wait, or give `--wait 60`. A dead one's lock is taken over by itself.
- **state, main is not origin/main**: bring `main` level (`git pull --ff-only`), or push nothing by hand and find out why.
- **state, contrib/***: cut a `night/<x>-land` branch from it, mend there, land that.
- **state, private-words missing**: write the file (see above).
- **merge**: merge `main` into the branch, settle the conflicts there, land again.
- **privacy**: the report names the file, the commit or the e-mail. Mend the line on the branch. A message or an author is mended by rewriting the branch's commits (`git rebase` with `reword`, or `git commit --amend --reset-author`). Never push it to see.
- **tests**: the log has the output. Mend on the branch, land again.
- **picture**: the viewer did not start, or drew one colour. Run the command from the log by hand.
- **push, origin/main moved**: someone landed first. Run the gate again.
- **LANDED, but the checkout did not follow**: the push went through. Move aside the files it names, then run `git merge --ff-only origin/main` in the checkout.

## Changing the gate

Change `tools/gate.py`, then run `python tools/gate_test.py`. It lands branches through the gate on a tiny repository of its own, never on the real remote, in about two minutes. A branch that changes the gate runs those trials as its tests.
