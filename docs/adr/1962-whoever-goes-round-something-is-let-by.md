# 1962: Whoever goes round something in the street is let by

Status: accepted
Date: 2027-01-02

## Context

Where something stands in a street with one lane each way, drivers go round it on the other side. Two
who did so from either end could stop nose to nose, and then each tried the other side every few
seconds, for 100 s in one case.

## Decision

- Whoever comes and sees somebody on their side of the road for that reason stops 12 m earlier than
  behind another car and keeps to the edge of the road (`traffic/facing.rs`).
- Whoever is not yet beside what they go round falls back into their lane when somebody comes.
- Of two who are both on the other side the one with the lower number goes on.
- Should they stand nose to nose all the same for 1.5 s, whoever lets the other by backs up, as far
  as there is room behind, until the other has 12 m. Who stands right behind backs up as well.
- Nobody goes round whoever is let by. After 30 s all try to get on as before.

## Consequences

- `TrafficWatch::longest_faced_s` tells how long two have stood so.
- A bicycle keeps half a metre from the side of a car that moves, and stays behind where there is no
  room for that. It still rides close past those that stand.
