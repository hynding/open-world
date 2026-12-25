# 0027: What each client is sent

Status: accepted, 2026-12-19.

## Context

Phase 6 is multiplayer. Until now the server sent every replicated
entity to every client on every tick, and the client drew the newest
snapshot. `check_together` (eight players on `NetHub`, 150 ms each way,
2% loss) measured that at 206 kB a second to each client on a coast
with almost nothing on it. A town would not fit down any real link, and
at fewer than sixty updates a second everything would move in jumps.

The roadmap names lightyear for this. Its replication works on Bevy's
own entities, and the rule here is that no library type crosses a port
and that interfaces live in open-world. The session's messages are
already core types sent as bytes through `NetPort`, so replication
stays in core and an adapter only carries bytes. Which transport
library carries them is decided in open-world-earth.

## Decision

- **A view for each client** (`ow_session::PeerView`). The server sends
  each client `Update` messages holding the entities within
  `net.interest_m` of that client's player (or at least `net.large_m`
  across, however far) whose state differs from what that client was
  last sent. Places are 32-bit offsets from the client's player and
  turns are four 16-bit numbers; what a thing looks like is sent the
  first time, on a change and on a refresh.
- **Nothing is acknowledged.** Every entity a client holds is sent
  again in full within `net.refresh_seconds`, where something comes to
  rest is sent twice, a farewell is said in three updates, and a
  client forgets what it has not heard of for `net.keep_seconds`. A
  lost update is made good in a second.
- **Rate, priority and budget.** `net.send_hz` updates a second.
  Things beyond `net.near_m` go in one update of `net.far_every`. Each
  client has `net.budget_bytes_s`; new things and nearer things go
  first, and the rest wait. No update is larger than the transport's
  largest message.
- **Smoothing on the client** (`ow_session::ClientView`). The client
  keeps the last four places of each entity and draws the world two
  update gaps in the past, moving evenly between what it was told. Its
  own player is not held back: it is drawn where last told, carried on
  as it was going for up to a gap and a half.
- **Where players are** is a resource, `Eyes`, kept by the module that
  places them. A client with no place there is sent everything.
- **A client in the same process** (an adapter whose capabilities say
  it is not remote) is told everything on every tick with no budget,
  and draws the newest, as before.
- A player's status is sent as often as updates are.

## Consequences

- `check_together`: each client is sent 19 kB a second in place of
  206 kB; a walking player moves at most 0.12 m between frames on
  another's screen with 2% of updates lost; a player 10 m beyond the
  reach of interest is no longer sent.
- A player's own step took two delays to show (0.40 s at 150 ms each
  way). Decision 0029 leads the player's own figure on foot.
- **A push is judged by what the player saw** (2026-12-25). Controls
  carry the server's tick that the player's screen was showing, and the
  server looks for whoever stood within reach at that tick, up to half a
  second back (`REWIND_TICKS`); a client that claims to see further back
  gains nothing by it. `check_rewind`, at 150 ms each way: 39 of 40
  pushes at a walking person land, where 24 did without. What is pushed
  is put down where it is now. Nothing else looks back yet: the grapple,
  using what is near and getting into a moving vehicle go by the present.
- Vehicles and loose things are smoothed like anything else.
- Things made on the client from tiles (ground, buildings, trees) are
  not affected: they never were replicated.
- The whole-world `Snapshot` message is still understood by a client,
  though the server no longer sends it.
