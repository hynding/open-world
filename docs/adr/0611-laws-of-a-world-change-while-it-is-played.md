# 0611: The laws of a world change while it is played

Date: 2026-12-30. Status: accepted.

## Context

Rules were given on the command line or by a mod before the start. Nobody plays with physics that
way: they want to stand on the pier, choose the Moon and jump.

## Decision

- **The settings have a page, "Physics of a world of your own"**: arcade or real handling, the
  place, the air, grip, bounce, the strength of things and the wind. It is kept with the player's
  settings and used whenever they play a world of their own.
- **A client asks and the server decides**, by a small message of its own (`WorldLaws`, version 1).
  In a world of one's own the answer is yes. On a server that others come into, only a moderator
  may, and whoever hosts a game for friends is one. Everybody is told the rules now in force.
- **Only `world.*`, `destruction.strength_scale` and `weather.wind_scale` can be asked for**, and
  a request is 2 KB at most. Rules of money, of law and of access are not for a request.
- **A scenario's own rules win** over what is asked, as do its courses: a run in which the laws
  changed after its first ten seconds is not kept as a record.
- **Recordings hold each change with its tick** (recordings version 8), so a replay ends in the
  same state. Recordings up to version 7 still read.

## Consequences

- `check_nature` changes the laws twice while recording and compares the replay.
- A saved game does not hold the laws: they come from the player's settings.
