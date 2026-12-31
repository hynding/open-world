# 1121: A player can hide from officers inside, and get out

Date: 2026-12-31. Status: accepted.

## Context

With officers who come upstairs (1120), a flat with one door could be a trap.

## Decision

- **Officers go by what they see and hear.** Inside, an officer sees to 100 degrees either side of
  where they face, and somebody at their back only within 1.3 m. Whoever keeps low behind a thing
  is hidden as outside. Somebody who walks upright within 7 m on the same storey is heard, and
  looked for where they were.
- **They go slower inside**: 3.6 m/s after somebody they see, 1.9 m/s while they look. A player runs
  at up to 7 m/s.
- **They look through the building once**, each officer to the nearest place none has come near,
  storey by storey, then come out and look round outside. A player nobody has seen for the time in
  `law.search_seconds` has got away, as before.
- **The lift is no free escape.** An officer in the hall as it leaves sees which floor it goes to.
  One who looks for somebody has its doors opened where it stands, and officers ride to the roof.
- **The player is told** when the first officer comes in.
- **Nobody is stopped through a floor**: inside, an officer has to be within 1 m up or down.

## Left out

An officer who guards the street door while others look, townspeople who tell where the player went,
and hiding inside furniture.
