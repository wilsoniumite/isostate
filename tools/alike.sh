#!/bin/bash
# alike.sh OLD NEW [COUNTRY ...]: do two programs live the same history? For whatever should change nobody's life: a refactor, a cut for speed, tidying.
# It says one of three things of each country: the same to the bit; the same as far as anything is told, kept otherwise; another history, from which month on and in which figures first.
# The first year of two planets with two kinds of luck and of two later centuries, and two small countries that grow old, in which people have died, shops
# closed, fields been sold and markets ended. One thread each, all side by side.
[ $# -ge 2 ] || { sed -n 2,5p "$0"; exit 2; }
OLD=$1; NEW=$2; shift 2
exec python "$(dirname "$0")/alike.py" "$OLD" "$NEW" ${@:-7:1+1 7:2+1 5:1+1 5:2+1 7@1900+1 7@1990+1 5/60x80:1+20 7/60x80:2+20}
