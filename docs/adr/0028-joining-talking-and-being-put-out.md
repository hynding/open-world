# 0028: Joining, talking and being put out

Status: accepted, 2026-12-19.

## Context

A session took in whoever connected, nameless, and forgot them when the
connection dropped. The multiplayer plan asks for joining and leaving,
reconnecting, text chat, kick and ban, limits, and no account beyond a
name and a private token kept on the device.

## Decision

- **A door on the server half** (`ow_runtime` lobby, run before the
  modules each tick). A client across a network says `Hello` (the play
  version it speaks, a name, its private number) and is sent `Welcome`
  or `Refusal` and cut off. Until it is a member its controls are
  ignored. A client in the same process is a member on connecting.
- **Refusals say why**: another version (and which the server speaks),
  full (`session.max_players`), banned, put out, or a name that cannot
  be used. A name already taken has a number added.
- **Who is here** is the `Members` resource for modules, and a
  `Roster` message to every member when it changes, pairing each name
  with the entity that is their player.
- **Talk**: a member's `Chat` is cleaned to one line of at most 200
  characters and passed to all by name; at most `session.chat_lines` in
  ten seconds from one member. The server speaks with an empty name
  and announces who joins, comes back and is put out.
- **Coming back**: a member with a private number who leaves has their
  place, heading, health and belongings kept for
  `session.rejoin_seconds`, and is put back with them on returning
  with the same number. Someone put out is not.
- **Whoever runs the server** asks through the `AdminRequests`
  resource: kick, ban (by private number and by name), lift a ban, or
  say. The `Bans` resource is the list, which reads and writes as text,
  so the host can keep it in a file from one run to the next.
- **A line beginning with `/` asks something of the server** and is
  passed on to nobody. `/mute NAME` stops the server sending that
  player's talk to whoever asked, `/unmute NAME` starts it again. It
  holds by the speaker's device for as long as the server runs, so
  coming back under another name does not undo it.
- On the client, Enter opens a line to say, the last five things said
  are shown for ten seconds, and a refusal or a lost connection is
  shown in the middle of the screen.

## Consequences

- The private number is a secret only by being unguessable, and is
  sent in the clear unless the transport encrypts. It identifies a
  device, not a person. Accounts are a later port.
- Bans outlast the server process where the host keeps the list (since
  2026-12-25). It holds the private numbers of the banned devices, so the
  file is as private as they are. Neighbouring servers of one map each
  keep their own list, of bans and of who is muted.
- A muted player is still seen. Positioned voice, quick signals,
  blocking, a server browser, invitations and roles are owed.
- A player who left at the wheel of a car comes back at its wheel if
  nobody has taken it since (added after this record was first
  written; `check_session` covers it). Aircraft, boats and the rest are
  not kept: their rider comes back on foot where they left.
- Names are written over the heads of other players within 80 m, from
  the roster (added later; `place_names`).

## Check

`check_session` in `ow-runtime`: on the slow hub, a welcome by name, a
second of the same name renamed, a silent client kept out, another
version and a fourth player refused with reasons, talk reaching all and
only five of ten lines at once, a cut-off player welcomed back within
half a metre of where they left, a kick, a ban, and the server's own
voice.
