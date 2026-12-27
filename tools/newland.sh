#!/bin/bash
# newland.sh PROGRAM [YEARS [COUNTRY ...]]: starts on new land with settlers, five small regions and Averil (planet 21), whole and at full size
x=$1; y=${2:-3}; shift 2 2>/dev/null || shift
exec python "$(dirname "$0")/lives.py" "$x" "$y" ${@:-5n:1 5n:2 7n:1 7n:5 7n:12 21wn:1}
