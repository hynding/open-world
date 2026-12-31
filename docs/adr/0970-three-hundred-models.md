# 0970: Three hundred models, and room on the wire for more

Date: 2026-12-31. Status: accepted.

## Context

The library of ADR 0620 held 72 models of things, and one byte named each look on the wire. That
byte had room for 128. The plan's catalogue asks for some 3,460 objects.

## Decision

- `ow-props` gets 224 more: food, things for a home, clothes, sport, toys, instruments, tools,
  furniture, what halls have, what shops stand their goods on, and things of the street. They are
  in files by where they are met: `pantry`, `shelf`, `dress`, `play`, `yard`, `living`, `public`,
  `fixtures` and `pavement`.
- These stand on what is under them: their foot is at zero, their back is to the wall and their
  front looks away from it. What hangs on a wall has its foot at the height it hangs at.
- The tests of ADR 0620 hold for all of them: at most 3,000 triangles, the size they say, faces
  that look out.
- A model's number is 16 bits wide. The first 128 keep the byte they had. For the rest byte 255
  is followed by the number, so what was recorded before still reads.
- A rug is no box to walk into, nor is a ball: `Prop::is_like_a_box`.

## Consequences

- Play messages get a new version. Recordings, saves and tiles keep theirs.
- Broken pieces have room for 63 kinds, as byte 255 is taken.
