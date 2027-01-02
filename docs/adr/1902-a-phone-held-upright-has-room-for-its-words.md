# 1902: A phone held upright has room for its words

Date: 2027-01-02. Status: accepted.

## Context

All 184 steps of the check of play were run with a touch screen's buttons at the size of a phone,
upright and lying, and the places of all words and buttons written down and compared. Upright, how
fast a vehicle goes, what the radio plays, what is offered and the help at the top lay under the
buttons or over the edge, for each kept clear of some of the others and not of all.

## Decision

- **What is at the sides is laid first, and what is in the middle keeps clear of all of it**: the map,
  the buttons, the speed and the radio.
- **Where words do not fit at their size they are tried smaller**, down to 0.56 of it and with
  sentences run together, before any
  goes under a button.
- **The speed goes under the small map** where the buttons reach over it.
- **On a phone held upright** the credits are written smaller, a task as well, and the time of day goes
  without the weather while there is a task or a list. On a small one the small map is 128 pixels wide.
- **What is told beside a task goes over what is offered**, on any phone.
- **The radio's line goes without the key for it** where there is no room, for a button has its name.

## Consequences

- `clear_left`, `clear_task`, `clear_top_buttons` and `clear_buttons` in `play/hud.rs` run in this order.
  Something new at a side is kept clear of by itself, if it is there before `clear_buttons` runs.
- Words said by others at the lower left of a phone held upright may still reach under a button.
- Names in the world may lie over the credits.
