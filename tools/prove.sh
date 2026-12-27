#!/bin/bash
# prove.sh NAME BEFORE [--alike | --weigh | --version]: is what lies in this copy of the project fit for main? Builds it, keeps the program under NAME, runs every smoke test, lives six
# countries and lays them beside those of BEFORE by the goals. About ten minutes. It ends with an error when something does not build, a test fails or a life stops.
#   --alike     for what should change no history: alike.sh instead of the six lives
#   --weigh     for a rule of the economy: six kinds of luck in the cool country and on planet 3 beside it, and whether a difference is more than luck
#   --version   before a version goes out: also later centuries and new land
exec python "$(dirname "$0")/prove.py" "$@"
