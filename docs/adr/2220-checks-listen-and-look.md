# 2220: The shared checks listen to sound, look at pictures and read tiles back

Status: accepted
Date: 2027-01-02

## Context

An adapter is known to be good when it passes the checks of its port. For some ports the checks
asked only that calls are taken and that nonsense is refused. An `AudioPort` that made no sound
passed, as did a `CodecPort` that decoded nothing, a `GeodataPort` that never found a tile and a
`NavPort` that said it went round walls and walked through them. Where there was one adapter,
nobody could notice.

## Decision

- `check_heard` opens a tape and measures what comes out: pitch, loudness, sides, distance,
  behind the head, Doppler, muffling, echo, endings, limits and streams.
- `check_pictures` decodes small pictures of every usual kind of PNG and JPEG and compares
  pixels, and hands over spoiled, cut and far too large ones.
- `check_tiles` reads back a tile and an index the source is known to hold, asks twice, and
  cancels one of several.
- `check_nav` has whoever says `avoids_obstacles` go round a hole, find no way between floors
  that do not touch, and mind how steep the walker can climb.
- The rules of hearing are `ow_port_audio::Hearing`, moved unchanged out of the first adapter, so
  that a world sounds alike on each library. `audio_through!` forwards the port to an engine
  behind a lock, and `recorded` tapes a session on any adapter.
- `check_render` and `check_physics`, 819 and 607 lines in one function, are cut by what they
  look at. They ask the same as before.
- `tests/careless.rs` holds adapters that promise more than they do, and fails when the checks
  let them pass. It also holds a small walker over triangles that passes `check_nav`, as no
  outside library stands behind that port yet.

## Consequences

- The null adapters pass `check_audio`, `check_codec` and `check_geodata` and are not run through
  the stronger ones, which a real adapter has to pass as well.
- A new check is written from what the game relies on, and tried on two adapters where there are
  two.
