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

What holds, in short: a toy a person can grasp over a true economy (some ten towns at the start,
houses as large as in the earlier version). No tuning and no tests of the economy before the
roadmap says so; smoke tests only. Causes, never caps. Builders run at effort `xhigh`. Two
chemicals (`BUILDERS.md` names them) stay unwritten: do not write them or pass them to anybody.
The earlier version lies in `../econsimgame`: read it, never change it. What the comparison with
it found is in `comparison/`.
