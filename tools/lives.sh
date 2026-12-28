#!/bin/bash
# lives.sh PROGRAM YEARS COUNTRY ...: lives countries side by side, one thread each, and says what they came to by the goals. lives.py has the rest
exec python "$(dirname "$0")/lives.py" "$@"
