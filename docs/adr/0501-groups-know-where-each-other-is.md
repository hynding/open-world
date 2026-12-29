# 0501: A group knows where its members are, and nobody else does

Date: 2026-12-29. Status: accepted. Builds on 0500.

## Context

Players see each other's names within 80 m. Friends farther apart could not find each
other, and telling everybody where everybody is would help those who mean harm.

## Decision

- **Every player is in a group, alone at first.** Two ways lead into another's: their
  invitation, or being asked by them on the server and saying yes. Nobody is put into a
  group without having chosen it.
- **Only members are told where members are** and what they are doing, a few times a
  second at the most and only when it changed. The server leaves everybody else out of
  the message, so a changed client learns nothing more.
- **Anyone can hide** and stay in the group, or leave it, at any time. Blocking somebody
  hides each from the other also there.
- **Members mark places for one another**, one mark each, which goes by itself after
  three minutes (`session.mark_seconds`).
- **`/g` and some words are heard by the group only.**
- **A group goes along between servers of one map**, in the message that hands a player
  over.
- **Friends and marks are told apart by shape as well as colour**: a disc and a ring for
  a friend, a square on its corner and a cross for a mark. On the small map those beyond
  its edge stand at the rim, on the side they are.

## Consequences

- Groups last as long as the session. There is no list of friends kept between sessions:
  players have no accounts, and an invitation does the same work.
- Voices still carry as far as they do in the air. A group has no channel of its own.
