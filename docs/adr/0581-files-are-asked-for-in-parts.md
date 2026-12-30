# 0581: A client asks for the files of mods in parts, and knows them by their digest

Status: accepted
Date: 2026-12-30

## Context

The files of a world's mods may be 16 MiB. Players join while others play, over any of four kinds of
connection, and often join the same server again or walk on to the next.

## Decision

- The server says how large each file is and its SHA-256 digest (`Modded`, version 2; play messages
  81). The client asks for a file it has not got, a part of 8 KiB at a time (`ModAsk`), up to eight
  parts ahead, and again for one that has not come in 8 seconds.
- The server gives a player at most one part in a tick and all players eight, each in turn. It keeps
  16 asks of a player and does not hear more, and gives nobody more than four times all there is.
- A file that has come whole is held to its digest. One that is something else is not kept and not
  asked for again. Those that are right are kept by digest, up to 32 MiB, for as long as the program
  runs.
- SHA-256 is written out in `ow-mods`: the core has no libraries of others, and it is short, does not
  change and has published examples to test it by.

## Consequences

- A player gets up to 480 KiB a second, and play goes on meanwhile. On a slow line 64 KiB are on
  their way at a time at most.
- Files are not kept on disk: the next time the program is started they come again.
