# 0681: People have voices without words

Date: 2026-12-30. Status: accepted.

## Context

People stop to talk with each other, sit at tables and speak to the player,
and all that was heard was a murmur when three or more were about. The plan
wants text on the screen and short wordless voices first, and leaves speech to
an adapter of its own.

## Decision

- Two sounds, a statement whose pitch falls and a question whose pitch rises,
  are played for whoever speaks. No word can be made out.
- How high somebody's voice is follows from who they are alone
  (`talk::voice_of`), so they keep it and everyone near hears the same one.
- The server says when somebody speaks to a player. It is a question when the
  line ends with a question mark.
- Two people who stand or sit within 1.7 m of each other within 14 m of the
  player take turns, by the clock everyone shares. The three nearest pairs are
  heard; the rest are the murmur.

## Consequences

- Nothing new is sent of what people say to each other.
- People who only wait side by side are taken to talk.
- Speech with words can take the place of both sounds later: the server
  already says who speaks and when, and the line is on the screen.
