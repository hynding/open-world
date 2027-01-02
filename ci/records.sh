#!/usr/bin/env bash
# Lists the decision records by number and title, and fails where two have the
# same number or the title has another number than the file.
set -euo pipefail
cd "$(dirname "$0")/../docs/adr"

awk '
    FNR == 1 {
        number = substr(FILENAME, 1, 4)
        title = $0
        sub(/^# *(ADR *)?/, "", title)
        if (substr(title, 1, 4) != number) wrong = wrong FILENAME ": its title has no " number "\n"
        if (number in file) wrong = wrong FILENAME ": " file[number] " has its number\n"
        file[number] = FILENAME
        print title
    }
    END { if (wrong != "") { printf "%s", wrong > "/dev/stderr"; exit 1 } }
' [0-9][0-9][0-9][0-9]-*.md
