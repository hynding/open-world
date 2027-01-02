# 2121: A ringing phone is answered on any device

Date: 2027-01-02. Status: accepted.

## Context

A ringing phone says "Press N to answer". On a phone screen or with a gamepad there is no key
N. The words stayed as they were, because the rewording of hints knew only the keys E, G, Q
and R, and nothing on the gamepad answered.

## Decision

- N counts as an offered key like the others. While a hint offers it, the gamepad's direction
  pad to the right presses it, and the touch layout has a button "Phone".
- The hint names what the player holds: "Tap Phone to answer".
- The letter N alone is not taken for a key. It is one only straight after "Press", since a
  street's name or a direction may hold a single N.

## Consequences

- A hint that offers the phone has to say "Press N".
- At other times the direction pad keeps its own meaning.
