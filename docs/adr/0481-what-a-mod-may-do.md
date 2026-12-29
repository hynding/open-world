# 0481: A mod does what it says it may, within fixed limits

Status: accepted
Date: 2026-12-29

## Context

A mod is written by a stranger. It runs on a server others play on, and part of it reaches every
player's machine.

## Decision

- To a player's machine go models and places, in words, which are read with the limits the server used:
  1 MiB a message, 64 KiB of text a mod, 12 mods, 32 models of 512 pieces, 64 places, 8,192 pieces
  standing. There are no addresses, files or code in them. Names are shown without control characters.
- A script changes nothing for players, the weather or the world unless its mod says `may players`,
  `may weather` or `may disasters`. Whoever chooses a mod reads that line; the log repeats it. A test
  has every function a script can call sorted into free, asked for, or a scenario's own, so a new one
  cannot be forgotten.
- What a mod says to players has its title before it, so it cannot pass for the game.
- A call has 5,000 operations and 256 calls into the world. A mod has 64 calls and 16 lines of log a
  second. After three calls that ran out of operations or twenty that failed it is stopped for good.
- A rule may be 0, or a tenth to ten times what it was. Rules about the server and its lines are kept
  back. Every item is held to sizes, weights and forces near those of the framework's own.
- The limits are counts and never the clock, so a replay stops a mod at the same call.

## Consequences

- 120 worlds with rules at the ends of those bounds, chosen by chance, ran for ten seconds each without
  a fault. Six of them are a check.
- A script written to be slow can still make a server late without breaking a limit:
  see earth's 0280 for what was measured. A server that is to run mods nobody has read wants them in a
  process of their own.
- Whether a mod is fit for others to see is not looked at. That needs someone to look, or a place
  where mods are shared.
