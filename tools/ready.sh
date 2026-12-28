#!/bin/bash
# ready.sh: commits that builders have tagged ready/PIECE-N and that main does not have yet, neither as they are nor as a cherry-pick. Look at every merge.
cd "$(dirname "$0")/.." || exit 1; n=0
of_main=$(git log -p -600 --no-merges main | git patch-id --stable | cut -d' ' -f1)
picked=$(git log --format=%B -800 main | grep -o 'cherry picked from commit [0-9a-f]*' | cut -d' ' -f5)
for t in $(git tag -l 'ready/*' --sort=creatordate); do h=$(git rev-parse "$t^{commit}")
  git merge-base --is-ancestor "$h" main && continue
  id=$(git show "$h" | git patch-id --stable | cut -d' ' -f1)
  [ -n "$id" ] && grep -q "^$id" <<< "$of_main" && continue
  grep -q "^$h" <<< "$picked" && continue
  echo "$t  $(git log -1 --format='%h %cd %s' --date=format:'%d %b %H:%M' "$h")"; n=$((n+1)); done
echo "$n ready"
