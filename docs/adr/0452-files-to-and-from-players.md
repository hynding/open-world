# 0452: Files to and from players have a port of their own

Date: 2026-12-29. Status: accepted. Builds on 0450.

## Context

A challenge is passed on as a file. Storage is the game's own: nobody finds
anything in the storage of a browser, and paths in it mean nothing to a player.

## Decision

- **`FilePort` gives a player a file and asks them for some.** Giving returns
  where they find it, in words. Asking returns what they have to do, if
  anything, and the files come later or never, as people may choose none.
- **The core decides what a file is called**, in letters, digits, dashes, dots
  and underscores, and every adapter refuses any other name. What comes in is no
  longer than 1 MB, and 32 files at once.
- **What came in is read like anything from a stranger** (0451), wherever it
  came from.

## Consequences

- `ow-null` has files in memory, and `ow-conformance` checks what an adapter
  can do without a person to choose.
- Pictures of photo mode keep their own way out for now.
