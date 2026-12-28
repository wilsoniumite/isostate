#!/bin/bash
# prove.sh NAME BEFORE [--alike | --weigh | --version] [COUNTRY ...]: is what lies in this copy of the project fit for main? Builds it, keeps the program under NAME, runs every smoke test, lives six
# countries and lays them beside those of BEFORE by the goals. BEFORE is a name under which something was proven, or the file of a program. About ten minutes, and as
# long again for the lives of BEFORE where it has none yet. It ends with an error when something does not build, a test fails or a life stops.
#   COUNTRY ... these instead of the six (iso.py says how a country is called)
#   --alike     for what should change no history: alike.sh instead of the six lives
#   --weigh     for a rule of the economy: six kinds of luck in the cool country and on planet 3 beside it, and whether a difference is more than luck
#   --version   before a version goes out: also later centuries, more new land, and the first year of a whole region
exec python "$(dirname "$0")/prove.py" "$@"
