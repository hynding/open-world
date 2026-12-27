# 0261: People stop to look, and some film it

Date: 2026-12-27. Status: accepted.

## Context

People fled from what frightened them and stopped for music, markets and film crews, but
walked past a burning tree, a broken hydrant or an ambulance as if nothing were there. The
feature list asks that they are curious, and that some film what they see (PPL-08).

## Decision

- The server keeps a list of sights near the players: trees that burn, water that shoots
  up, someone who is helped, and ambulances, police cars and fire engines that stand where
  they were called to. Each has a distance at which people stay.
- Sights are one more kind of the stages people already stop at. There are two rings of
  places round each; people take the free one nearest to where they come from and never
  cross a road or a building for it.
- Whether someone stops, for how long and whether they film follows from their number and
  that of the sight. The rules are under `street.onlook*` and `street.films_share`.
- Who films is drawn with `StandIn::Filming`: both hands at a phone before the face. This
  came with play messages 57, which had not been published yet.
- People who take the bus are not among the joggers beside a road.

## Consequences

- Leaking gas draws nobody: people are to stay away from it.
- What they film is not kept, and does not come up again in what they say.
