# 0062: Voices carry over the edge between servers

Date: 2026-12-25. Status: accepted. Adds to 0061.

## Context

Players near the edge between two servers of one map see each other, and
could not hear each other speak.

## Decision

- **A server gives speech to the neighbour, not to the neighbour's clients.**
  When a player speaks, their server looks at where each neighbour's players
  were last said to be. A neighbour with one within the voice's reach is given
  the frame as `SpeechAcross`, under the servers' shared key.
- **The neighbour decides who hears it**, by its own rules and lists, as the
  player it already shows on its side. Its clients cannot tell the difference.
- **Muting and blocking work by device over the edge.** The message has the
  speaker's private number and those of whoever they have blocked. Servers of
  one map already trust each other with these when a player walks over. A
  player over the edge can be muted or blocked by name once they have been
  heard.
- **The host carries it unreliably** where the connection can, and drops what
  it cannot send at once.

## Consequences

- `check_voice_across` has two servers and three players: who hears whom over
  the edge, muted, blocked either way, a frame without the key, and a speaker
  who walks over.
- Speech over the edge arrives later by the time between the servers, and
  between two servers of the dedicated kind it goes over their WebSocket.
- Whom a player has muted or blocked stays on the server they told. Someone
  who walks over has to say it again there.
