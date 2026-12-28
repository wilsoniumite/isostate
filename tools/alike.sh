#!/bin/bash
# alike.sh OLD NEW [COUNTRY ...]: do two programs live the same history? For whatever should change nobody's life: a refactor, a cut for speed, tidying.
# It says one of three things of each country: the same to the bit; the same as far as anything is told, kept otherwise; another history, from which month on and in which figures first.
# The first year of two planets with two kinds of luck, a year of 1900 and one of 1990, and two small countries that grow old: within ten years nine in ten of the families that
# ever were are gone, and half the works. One thread each, all side by side: some five minutes while others are at work on the computer. A refactor may also want its own country.
[ $# -ge 2 ] || { sed -n 2,5p "$0"; exit 2; }
OLD=$1; NEW=$2; shift 2
exec python "$(dirname "$0")/alike.py" "$OLD" "$NEW" ${@:-7:1+1 7:2+1 5:1+1 5:2+1 7/60x80@1900+1 7/60x80@1990+1 5/60x80:1+8 7/40x60:2+14}
