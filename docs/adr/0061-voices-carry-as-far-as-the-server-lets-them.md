# 0061: Voices carry as far as the server lets them

Date: 2026-12-25. Status: accepted.

## Context

Players in one session can type to each other and not speak. Speech is a
stream of small pieces that are worthless when late, it comes from a device
the player must agree to use, and it needs a codec, which the core may not
name.

Clients could send speech straight to each other. That shows every player
the others' network addresses, and leaves muting, blocking and distance to
the good manners of each client.

## Decision

- A new port crate, `ow-port-voice`, has a microphone and a voice codec.
  Speech has one form everywhere: one channel, 24,000 samples a second, 20 ms
  a frame. The null codec is mu-law, which works and is large.
- `AudioPort` gains streams: sound that is fed as it is made and placed like
  any other.
- Speech goes through the server as `Speech`, one frame a message,
  unreliably. The server says who is speaking and does not look inside the
  sound. It passes a frame to members within `voice.range_m` (40 m), not to
  whoever muted the speaker or is blocked either way, and to each listener
  only the nearest `voice.speakers_at_once` (6). One player's frames are held
  to 60 a second.
- `voice.range_m = 0` turns voices off, and clients are told in the welcome.
- A client speaks while B is held, or whenever the player speaks if they
  choose. The microphone is opened at the first press, not before, and closed
  20 s after the last.
- A listener holds a speaker's first four frames before playing them, puts
  them in order, makes up to five lost ones up, and skips ahead when too many
  wait. The voice comes from where the speaker is drawn, at mouth height.
- What a player hears is heard from where their character stands, turned as
  the camera is.

## Consequences

- `check_voice` runs three players on a slow, lossy network: who hears whom by
  name, distance, muting, blocking, a flood and a stranger.
- Speech is heard about a tenth of a second after it arrives. Someone in the
  same room is heard later through the game than through the air.
- The play format is unchanged; a client from before leaves the new message
  alone.
- A voice does not carry over the edge between two servers of one map (it does
  since 0062), and is
  not muffled by walls.
- Speech is not recorded, saved or logged. The log says who is speaking.
- `/block` and moderators' `/kick` and `/ban` are the only tools against abuse
  by voice; there is no way to silence someone for everybody and leave them in.
