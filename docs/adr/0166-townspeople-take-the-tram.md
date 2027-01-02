# 0166: Townspeople take the tram

Date: 2026-12-26. Status: accepted. Builds on the riders of buses.

## Context

Some of the people on the streets waited at bus stops, rode and got off again.
Trams stood empty: their stops are on the track, on platforms away from the
pavement that people walk along.

## Decision

- A tram stop has a place to wait on each side of the track, unless another
  track is there.
- Those who take buses take trams too. Someone who comes within 22 metres of
  such a place walks straight over to it, if no road for cars, no track and no
  house is between, and waits a little short of it, each in their own spot.
- They get on by the nearest door, and off by one from which they can reach a
  path to walk on along. If there is none, they stay on for another stop.
- They ride one or two stops. Bus riders still ride up to three.

## Consequences

- A stop in the middle of a road that is reached only by a crossing gets
  nobody.
- Riders of a tram that leaves the map go home with it.
- Nothing new is sent.
