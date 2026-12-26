# 0216: An aeroplane on floats

Date: 2026-12-26. Status: accepted.

## Context

The vehicles plan and the catalogue (VEH-05) list seaplanes. An aeroplane that touched
the water was wrecked, and the aeroplane itself was drawn from a few boxes.

## Decision

- A seaplane is the light aeroplane on floats: `FloatRules` (`floats.*`) say what they
  add in mass and drag, how much stronger its engine is, how high it stands and how hard
  the water holds it. It has wheels in its floats, so that it can land on a runway too.
- It is moored with the boats, 34 m from the first of them. Rule `floats.present` leaves
  it out. A scenario puts one out as `seaplane`.
- On the water it has no brakes and steers slowly. It comes down on the water as others
  do on land, and too hard a touch wrecks it as there. Whoever gets out steps off the
  float into the sea.
- It is a ride of its own in handovers and saves. Saves have version 9 and older ones are
  still read; play messages have version 48 for its figure.
- Aeroplanes have a rounded body, a tapered wing with struts, a cabin of glass and a fin.

## Consequences

- Waves lift it but do not trip it, however high they are.
- It leaves no wake yet.
