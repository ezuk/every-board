#!/bin/bash
# Runs a heavy command when it is its turn, so that agents working at the same time share the Mac.
# Usage: tools/dev/heavy.sh command [arguments...]
# At most 4 of them run at once, or as many as $TMPDIR/ludii-heavy/slots says, all at low priority.
# Whoever has waited longest is next.
# LANE=short is for commands of a few minutes, such as a build. They have a queue and 2 places of
# their own ($TMPDIR/ludii-heavy/short/slots).
# While tools/dev/light.py is on, it is at most 2 and 1, on the efficiency cores.
set -uo pipefail
ALL=${TMPDIR:-/tmp}/ludii-heavy
QUEUE=$ALL most=4 few=2
[ "${LANE:-}" != short ] || QUEUE=$ALL/short most=2 few=1
mkdir -p "$QUEUE/waiting"
ticket=$QUEUE/waiting/$(date +%s).$$
mine=
: >"$ticket"
trap 'rm -f "$ticket"; leave' EXIT
trap 'exit 143' HUP INT TERM

# Gives the turn back, unless somebody else has it by now.
leave() {
    [ -n "$mine" ] && [ "$(cat "$mine/owner" 2>/dev/null)" = "$$" ] || return 0
    rm -f "$mine/owner"
    rmdir "$mine"
}

# How many commands may run at once.
slots() {
    local slots=$most
    [ -r "$QUEUE/slots" ] && read -r slots <"$QUEUE/slots"
    if light && [ "$slots" -gt "$few" ]; then slots=$few; fi
    echo "$slots"
}

# Whether the owner needs the Mac now.
light() {
    local until=0
    [ -r "$ALL/light-until" ] && read -r until <"$ALL/light-until"
    [ "$(date +%s)" -lt "$until" ]
}

# Whether nobody who is still there came earlier.
first() {
    local other
    for other in "$QUEUE"/waiting/*; do
        [ "$other" = "$ticket" ] && return 0
        kill -0 "${other##*.}" 2>/dev/null && return 1
        rm -f "$other"
    done
}

# Frees the turn of a command that was stopped, with or without a note of who it was.
free() {
    local owner=
    [ -r "$1/owner" ] && read -r owner <"$1/owner"
    if [ -n "$owner" ]; then
        kill -0 "$owner" 2>/dev/null || { rm -f "$1/owner" && rmdir "$1" 2>/dev/null; }
    elif [ -n "$(find "$1" -maxdepth 0 -mmin +1 2>/dev/null)" ]; then
        rmdir "$1" 2>/dev/null
    fi
}

until [ -n "$mine" ]; do
    if first; then
        last=$(slots)
        for ((slot = 1; slot <= last; slot++)); do
            if mkdir "$QUEUE/$slot" 2>/dev/null; then
                mine=$QUEUE/$slot
                echo $$ >"$mine/owner"
                break
            fi
            free "$QUEUE/$slot"
        done
    fi
    [ -n "$mine" ] || sleep 2
done
rm -f "$ticket"
if light; then
    taskpolicy -b nice -n 10 "$@"
else
    nice -n 10 "$@"
fi
