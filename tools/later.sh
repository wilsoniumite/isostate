#!/bin/bash
# later.sh PROGRAM: a full year in later centuries on several planets, before a version is packed or a merge that touches the first day is believed
exec python "$(dirname "$0")/lives.py" "$1" 1 3@1900 7@1800 5@1990 2@1990 7@1900 7@1990 1@1900
