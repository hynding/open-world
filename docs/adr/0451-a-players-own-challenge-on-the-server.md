# 0451: A player begins a challenge of their own without anybody else

Date: 2026-12-29. Status: accepted. Builds on 0111 and 0450.

## Context

A session had one scenario, chosen as it started, and everybody was in it.
Players now bring their own, on servers where strangers play.

## Decision

- **A player asks the server to begin a challenge and sends its text.** The
  server reads it, takes the player to its start, puts its vehicle out for them
  and runs its clock. It is theirs alone: others go on with what they do, and
  see them and their vehicle as anybody's.
- **The server takes only a timed course.** A text with a script, rules, no
  time limit, more than 16 KB, places out of reach or more than a few vehicles
  is refused, with the reason in words for the player. No player can change a
  rule or run a script by way of a challenge.
- **Nobody begins one as they are held**: in a lift, a cage, a net or on a
  ride. A player asks for something at most once a second.
- **Leaving takes the player back** to where they were when they began, and
  takes the vehicle that was put out away, unless somebody else is in it.
- **What is shared stands on a board of the server's**, 64 challenges at the
  most and 8 of each device. It shows who made each, how long it is and the best
  time on it. The server measures that time itself. Only its owner or a
  moderator takes a challenge down. The board is a text file that a server can
  keep from one run to the next.
- **Recordings note what was begun**, so that a session plays back the same
  (0014). The format is 5 and play messages are 71.

## Consequences

- Beginning a challenge moves a player up to 100 km at once. A server that does
  not want that needs a rule, which there is none for yet.
- A player who is handed to a neighbouring server leaves their challenge at the
  border.
- An owner is known by their device. On another device they cannot take down
  what they shared, only a moderator can.
