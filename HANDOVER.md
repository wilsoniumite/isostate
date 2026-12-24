# If you are taking over

You are managing the building of Isolated State for Stella, who is its designer. She steers by
playing and talking; you decide the order and the method. "I want you to be able to feel like
this is yours just as much as it is mine."

1. Read `ROADMAP.md` first: the one question (features or tuning?), the list of gaps, the last
   zoom-out. Then `ARCHITECTURE.md`, `TREATIES.md`, `BUILDERS.md`, and `TOY.md`.
2. The design is `isolated-state-design/`. Her words in quotation marks decide.
3. `git log`, `git status` and `git worktree list` say what is under way. Builders work in
   worktrees on branches of their own; you merge. **Nothing is pushed anywhere without her word.**
4. After every compaction, and before calling a stage done, run the workflow `zoom-out`
   (`.claude/workflows/zoom-out.js`) and log the answer in `ROADMAP.md`.

What holds, in short: few towns a person can grasp (some fifteen in a region) at true sizes,
over a true economy. No tuning and no tests of the economy before the roadmap says so; smoke
tests only. Causes, never caps. Builders run at effort `xhigh`, some eight at a time.
The earlier version lies in `../econsimgame`: read it, never change it. What the comparison with
it found is in `comparison/`. The folder `game-design/` belongs to Stella and another session (the
game above the sandbox, after the first release): leave it alone, and add files to a commit by
name.

The briefs for every missing piece are in `.claude/workflows/missing-pieces.js`: run it as a workflow
with `{ which: ["water_and_wires", ...] }`, after a look at the gap table for what is done. What the
builders and readers reported is in `.claude/reports/`.

How work goes round: a builder gets one missing piece and a copy of the project; when they are
done their branch is merged into `merge-1` (the worktree `D:/WS/isostate-work/merge`), built there,
the smoke tests are run (`iso-run check --all`), pictures are looked at, and `main` is moved up
to it. Then the copy is removed (each is some 3 GB) and its branch kept.

**Work on drive D.** Stella said so on 24 December 2026: it is large and quick, and C is nearly full.
Copies are in `D:/WS/isostate-work/copies/`, scratch files in `D:/WS/isostate-work/scratch/`; the
workflow sees to both. The builders who began before that still have theirs in `.claude/worktrees/`.
`D:/Temp/isostate` is older work of somebody else's: leave it.

The entries for saltpetre and explosives in `facts/` were filled in by Stella herself after a
safety filter stopped a builder. Claude does not write, rework or explain them; they are used like
any other good.

## Under way in the night of 24 December 2026

Each piece runs as a workflow of its own: a builder, then a second pair of eyes that tries to refute
the report and mends. A finished branch is merged at once, with `join.sh` in
`D:/WS/isostate-work/scratch/manager/` (main into `merge-1`, the branch, its report, build, smoke
tests), then `git merge --ff-only merge-1` in the main folder.

In: sourced numbers, what only works together, drawn pieces, ground of their own, what the player
lacks, losses and houses, ways that get built. Their reports are in `.claude/reports/`.

| Piece | Copy | Branch | State at 01:20 |
|---|---|---|---|
| the first day | `.claude/worktrees/wf_3f8cbf24-391-1` | `worktree-wf_3f8cbf24-391-1` | second reader |
| how towns look | `.claude/worktrees/wf_3f8cbf24-391-2` | `worktree-wf_3f8cbf24-391-2` | second reader |
| water, gas and current | `.claude/worktrees/wf_8456b590-efa-1` | `worktree-wf_8456b590-efa-1` | second reader |
| what the later centuries bring | `.claude/worktrees/wf_0f7d393b-c64-1` | `worktree-wf_0f7d393b-c64-1` | second reader |
| land and herds | `.claude/worktrees/wf_2084868e-41c-1` | `worktree-wf_2084868e-41c-1` | second reader |
| taking up ideas | `.claude/worktrees/wf_f7f2ee84-da3-1` | `worktree-wf_f7f2ee84-da3-1` | builder |
| work in the fields | `D:/WS/isostate-work/copies/field-work` | `piece/field-work` | builder |
| money | `D:/WS/isostate-work/copies/money` | `piece/money` | builder |
| true bills | `D:/WS/isostate-work/copies/true-bills` | `piece/true-bills` | builder |

Then, as the pieces they touch come in: `start_later` (after the first day), `harvests` (after land
and herds), `lives` and `households` (after the first day and later life), `quick`; then the small
faults in `OPEN.md`, a zoom-out, and `pop_in` last of all. The usual start (twenty unseen years) has to
be run again once the first day is in: on 24 December it left 87,000 and 118,000 people of 192,700.
A copy whose branch is not in `main` holds work: look at `git log main..BRANCH` before removing one.
