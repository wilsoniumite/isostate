#!/bin/bash
# under_way.sh: every copy of the project, its branch, how far it is from main, how many files it has changed, and when it was last touched. Ask it and no page.
cd "$(dirname "$0")/.." || exit 1; W=${ISO_WORK:-D:/WS/isostate-work}
echo "| Copy | Branch | Commits not in main | Files changed | Not committed | Last commit |"; echo "|---|---|---|---|---|---|"
git worktree list --porcelain | grep '^worktree ' | cut -d' ' -f2- | while read -r w; do
  case "$w" in "$W"/*) ;; *) continue ;; esac
  h=$(git -C "$w" rev-parse HEAD)
  echo "| $(basename "$w") | \`$(git -C "$w" branch --show-current)\` | $(git rev-list --no-merges --count main.."$h") | $(git diff --name-only "$(git merge-base main "$h")" "$h" | wc -l) | $(git -C "$w" status --short | wc -l) | $(git log -1 --format='%cd' --date=format:'%d %b %H:%M' "$h") |"
done
